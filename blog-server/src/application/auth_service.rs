use std::sync::Arc;

use argon2::password_hash;
use tracing::info;

use crate::{
    data::user_repository::UserRepository,
    domain::{
        error::DomainError,
        user::{AuthResponse, LoginRequest, NewPassword, RegisterRequest, User},
    },
    infrastructure::{
        jwt::JwtService,
        security::{hash_password, verify_password},
    },
};

pub struct AuthService<R: UserRepository> {
    repository: Arc<R>,
    jwt: Arc<JwtService>,
}

impl<R: UserRepository> AuthService<R> {
    pub fn new(repository: Arc<R>, jwt: Arc<JwtService>) -> Self {
        Self { repository, jwt }
    }

    pub async fn register(&self, request: RegisterRequest) -> Result<AuthResponse, DomainError> {
        let RegisterRequest {
            username,
            email,
            password,
        } = request;
        let password = NewPassword::try_from(password)?;

        let hash = tokio::task::spawn_blocking(move || hash_password(&password))
            .await
            .map_err(|error| {
                DomainError::Internal(format!("password hashing task failed: {error}"))
            })?
            .map_err(|error| DomainError::Internal(format!("password hashing failed: {error}")))?;

        let user = self.repository.create(&username, &email, &hash).await?;
        info!(user_id = user.id, email = %user.email(), "user created");
        self.auth_response(user)
    }

    pub async fn login(&self, request: LoginRequest) -> Result<AuthResponse, DomainError> {
        let LoginRequest { username, password } = request;
        let user = self
            .repository
            .find_by_username(&username)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;

        let hash = user.password_hash.clone();
        tokio::task::spawn_blocking(move || verify_password(&password, &hash))
            .await
            .map_err(|error| {
                DomainError::Internal(format!("password verification task failed: {error}"))
            })?
            .map_err(|error| match error {
                password_hash::Error::PasswordInvalid => DomainError::InvalidCredentials,
                _ => DomainError::Internal(format!("password verification failed: {error}")),
            })?;

        self.auth_response(user)
    }

    fn auth_response(&self, user: User) -> Result<AuthResponse, DomainError> {
        let token = self
            .jwt
            .generate_token(user.id, user.username())
            .map_err(|error| DomainError::Internal(format!("JWT generation failed: {error}")))?;
        Ok(AuthResponse { token, user })
    }
}

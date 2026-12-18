use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::error::DomainError;

#[derive(Serialize)]
pub struct User {
    pub id: i64,
    username: String,
    email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn new(
        id: i64,
        username: String,
        email: String,
        password_hash: String,
        created_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        Self::validate_identity(&username, &email)?;

        Ok(Self {
            id,
            username,
            email,
            password_hash,
            created_at,
        })
    }

    pub fn validate_identity(username: &str, email: &str) -> Result<(), DomainError> {
        if username.trim().is_empty() || email.trim().is_empty() {
            return Err(DomainError::Validation(
                "username and email are required".into(),
            ));
        }
        if username.chars().count() > 255 || email.chars().count() > 255 {
            return Err(DomainError::Validation(
                "username and email must be at most 255 characters long".into(),
            ));
        }

        Ok(())
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn email(&self) -> &str {
        &self.email
    }
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

impl RegisterRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        User::validate_identity(&self.username, &self.email)?;
        if self.password.is_empty() {
            return Err(DomainError::Validation("password is required".into()));
        }

        Ok(())
    }
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

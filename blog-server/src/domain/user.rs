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

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn email(&self) -> &str {
        &self.email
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
        if username.contains('\0') || email.contains('\0') {
            return Err(DomainError::Validation(
                "username and email must not contain a null character".into(),
            ));
        }

        Ok(())
    }
}

pub struct NewPassword(String);

impl NewPassword {
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl TryFrom<String> for NewPassword {
    type Error = DomainError;

    fn try_from(password: String) -> Result<Self, Self::Error> {
        if password.is_empty() {
            return Err(DomainError::Validation("password is required".into()));
        }

        Ok(Self(password))
    }
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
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

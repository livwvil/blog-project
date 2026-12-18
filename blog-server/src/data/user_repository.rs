use async_trait::async_trait;
use sqlx::{PgPool, Row, postgres::PgRow};
use tracing::{error, info};

use crate::domain::{error::DomainError, user::User};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(
        &self,
        username: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User, DomainError>;

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, DomainError>;
}

#[derive(Clone)]
pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(
        &self,
        username: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User, DomainError> {
        User::validate_identity(username, email)?;

        let user = sqlx::query(
            r#"
            INSERT INTO users (username, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING id, username, email, password_hash, created_at
            "#,
        )
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!(%e, "failed to create user");
            if let Some(db_error) = e.as_database_error()
                && db_error.is_unique_violation()
                && matches!(
                    db_error.constraint(),
                    Some("users_username_key" | "users_email_key")
                )
            {
                return DomainError::UserAlreadyExists;
            }

            DomainError::Internal(format!("database error: {}", e))
        })
        .and_then(map_row)?;

        info!(user_id = user.id, email = %user.email(), "user created");
        Ok(user)
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, DomainError> {
        sqlx::query(
            r#"
            SELECT id, username, email, password_hash, created_at
            FROM users
            WHERE username = $1
            "#,
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            error!(%e, username, "failed to find user by username");
            DomainError::Internal(format!("database error: {}", e))
        })
        .and_then(|row| row.map(map_row).transpose())
    }
}

fn map_row(row: PgRow) -> Result<User, DomainError> {
    let decode_error = |e: sqlx::Error| {
        error!(%e, "failed to decode user row");
        DomainError::Internal(format!("failed to decode user row: {e}"))
    };

    let id = row.try_get("id").map_err(decode_error)?;
    User::new(
        id,
        row.try_get("username").map_err(decode_error)?,
        row.try_get("email").map_err(decode_error)?,
        row.try_get("password_hash").map_err(decode_error)?,
        row.try_get("created_at").map_err(decode_error)?,
    )
    .map_err(|error| {
        error!(%error, user_id = id, "invalid user data in database");
        DomainError::Internal(format!("invalid user data in database: {error}"))
    })
}

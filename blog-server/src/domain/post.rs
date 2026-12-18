use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::error::DomainError;

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Post {
    pub fn new(
        id: i64,
        title: String,
        content: String,
        author_id: i64,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        Self::validate_fields(Some(&title), Some(&content))?;

        Ok(Self {
            id,
            title,
            content,
            author_id,
            created_at,
            updated_at,
        })
    }

    pub fn validate_fields(
        title: Option<&str>,
        content: Option<&str>,
    ) -> Result<(), DomainError> {
        if let Some(title) = title {
            Self::validate_field("title", title)?;
        }
        if let Some(content) = content {
            Self::validate_field("content", content)?;
        }
        Ok(())
    }

    fn validate_field(field: &str, value: &str) -> Result<(), DomainError> {
        if value.trim().is_empty() {
            return Err(DomainError::Validation(format!("{field} is required")));
        }
        if value.contains('\0') {
            return Err(DomainError::Validation(format!(
                "{field} must not contain a null character"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct CreatePostRequest {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePostRequest {
    pub title: Option<String>,
    pub content: Option<String>,
}

impl UpdatePostRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.title.is_none() && self.content.is_none() {
            return Err(DomainError::Validation(
                "at least one of title or content is required".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct ListPostsResponse {
    pub posts: Vec<Post>,
    pub total: i64,
    pub limit: u32,
    pub offset: u32,
}

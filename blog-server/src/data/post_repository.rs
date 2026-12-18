use async_trait::async_trait;
use sqlx::{PgPool, Row, postgres::PgRow};
use tracing::{error, info};

use crate::domain::{error::DomainError, post::Post};

pub struct PostPage {
    pub posts: Vec<Post>,
    pub total: i64,
}

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn create(&self, author_id: i64, title: &str, content: &str)
    -> Result<Post, DomainError>;

    async fn get(&self, id: i64) -> Result<Option<Post>, DomainError>;

    async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        content: Option<&str>,
    ) -> Result<Post, DomainError>;

    async fn delete(&self, id: i64) -> Result<(), DomainError>;

    async fn list(&self, limit: u32, offset: u32) -> Result<PostPage, DomainError>;
}

#[derive(Clone)]
pub struct PostgresPostRepository {
    pool: PgPool,
}

impl PostgresPostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PostRepository for PostgresPostRepository {
    async fn create(
        &self,
        author_id: i64,
        title: &str,
        content: &str,
    ) -> Result<Post, DomainError> {
        let post = sqlx::query(
            r#"
            INSERT INTO posts (author_id, title, content)
            VALUES ($1, $2, $3)
            RETURNING id, title, content, author_id, created_at, updated_at
            "#,
        )
        .bind(author_id)
        .bind(title)
        .bind(content)
        .fetch_one(&self.pool)
        .await
        .and_then(map_row)
        .map_err(|e| {
            error!(%e, author_id, "failed to create post");
            DomainError::Internal(format!("database error: {}", e))
        })?;

        info!(post_id = post.id, author_id, "post created");
        Ok(post)
    }

    async fn get(&self, id: i64) -> Result<Option<Post>, DomainError> {
        sqlx::query(
            r#"
            SELECT id, title, content, author_id, created_at, updated_at
            FROM posts
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .and_then(|row| row.map(map_row).transpose())
        .map_err(|e| {
            error!(%e, post_id = id, "failed to fetch post");
            DomainError::Internal(format!("database error: {}", e))
        })
    }

    async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        content: Option<&str>,
    ) -> Result<Post, DomainError> {
        let post = sqlx::query(
            r#"
            UPDATE posts
            SET title = COALESCE($2, title),
                content = COALESCE($3, content),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, title, content, author_id, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(title)
        .bind(content)
        .fetch_optional(&self.pool)
        .await
        .and_then(|row| row.map(map_row).transpose())
        .map_err(|e| {
            error!(%e, post_id = id, "failed to update post");
            DomainError::Internal(format!("database error: {}", e))
        })?
        .ok_or(DomainError::PostNotFound(id))?;

        info!(post_id = post.id, "post updated");
        Ok(post)
    }

    async fn delete(&self, id: i64) -> Result<(), DomainError> {
        let result = sqlx::query("DELETE FROM posts WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                error!(%e, post_id = id, "failed to delete post");
                DomainError::Internal(format!("database error: {}", e))
            })?;

        if result.rows_affected() == 0 {
            return Err(DomainError::PostNotFound(id));
        }

        info!(post_id = id, "post deleted");
        Ok(())
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<PostPage, DomainError> {
        sqlx::query(
            r#"
            SELECT page.id, page.title, page.content, page.author_id,
                   page.created_at, page.updated_at, totals.total
            FROM (SELECT COUNT(*) AS total FROM posts) AS totals
            LEFT JOIN (
                SELECT id, title, content, author_id, created_at, updated_at
                FROM posts
                ORDER BY created_at DESC, id DESC
                LIMIT $1 OFFSET $2
            ) AS page ON TRUE
            ORDER BY page.created_at DESC, page.id DESC
            "#,
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await
        .and_then(|rows| {
            let total = rows.first().map_or(Ok(0), |row| row.try_get("total"))?;
            let mut posts = Vec::with_capacity(rows.len());
            for row in rows {
                if row.try_get::<Option<i64>, _>("id")?.is_some() {
                    posts.push(map_row(row)?);
                }
            }
            Ok(PostPage { posts, total })
        })
        .map_err(|e| {
            error!(%e, limit, offset, "failed to list posts");
            DomainError::Internal(format!("database error: {}", e))
        })
    }
}

fn map_row(row: PgRow) -> Result<Post, sqlx::Error> {
    Ok(Post::new(
        row.try_get("id")?,
        row.try_get("title")?,
        row.try_get("content")?,
        row.try_get("author_id")?,
        row.try_get("created_at")?,
        row.try_get("updated_at")?,
    ))
}

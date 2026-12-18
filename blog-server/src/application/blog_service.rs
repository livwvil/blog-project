use std::sync::Arc;

use tracing::info;

use crate::{
    data::post_repository::{PostPage, PostRepository},
    domain::{
        error::DomainError,
        post::{CreatePostRequest, ListPostsResponse, Post, UpdatePostRequest},
    },
};

const DEFAULT_PAGE_LIMIT: u32 = 10;
const MAX_PAGE_LIMIT: u32 = 100;

pub struct BlogService<R: PostRepository> {
    repository: Arc<R>,
}

impl<R: PostRepository> BlogService<R> {
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    pub async fn create_post(
        &self,
        author_id: i64,
        request: CreatePostRequest,
    ) -> Result<Post, DomainError> {
        let post = self
            .repository
            .create(author_id, &request.title, &request.content)
            .await?;
        info!(post_id = post.id, user_id = author_id, "post created");
        Ok(post)
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, DomainError> {
        self.repository
            .get(id)
            .await?
            .ok_or(DomainError::PostNotFound(id))
    }

    pub async fn update_post(
        &self,
        id: i64,
        user_id: i64,
        request: UpdatePostRequest,
    ) -> Result<Post, DomainError> {
        self.ensure_author(id, user_id).await?;
        request.validate()?;
        let post = self
            .repository
            .update(id, request.title.as_deref(), request.content.as_deref())
            .await?;
        info!(post_id = post.id, user_id, "post updated");
        Ok(post)
    }

    pub async fn delete_post(&self, id: i64, user_id: i64) -> Result<(), DomainError> {
        self.ensure_author(id, user_id).await?;
        self.repository.delete(id).await?;
        info!(post_id = id, user_id, "post deleted");
        Ok(())
    }

    pub async fn list_posts(
        &self,
        limit: Option<u32>,
        offset: u32,
    ) -> Result<ListPostsResponse, DomainError> {
        let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
        if !(1..=MAX_PAGE_LIMIT).contains(&limit) {
            return Err(DomainError::Validation(format!(
                "limit must be between 1 and {MAX_PAGE_LIMIT}"
            )));
        }

        let PostPage { posts, total } = self.repository.list(limit, offset).await?;
        Ok(ListPostsResponse {
            posts,
            total,
            limit,
            offset,
        })
    }

    async fn ensure_author(&self, id: i64, user_id: i64) -> Result<(), DomainError> {
        let post = self.get_post(id).await?;
        if post.author_id != user_id {
            return Err(DomainError::Forbidden);
        }
        Ok(())
    }
}

use std::sync::Arc;

use blog_proto::v1::{self as proto, blog_service_server::BlogService as GrpcBlogService};
use chrono::{DateTime, Utc};
use prost_types::Timestamp;
use tonic::{Code, Request, Response, Status};

use crate::{
    application::{auth_service::AuthService, blog_service::BlogService},
    data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository},
    domain::{
        error::DomainError,
        post::{CreatePostRequest, Post, UpdatePostRequest},
        user::{AuthResponse, LoginRequest, RegisterRequest},
    },
    infrastructure::jwt::JwtService,
};

pub struct BlogGrpcService {
    auth: Arc<AuthService<PostgresUserRepository>>,
    blog: Arc<BlogService<PostgresPostRepository>>,
    jwt: Arc<JwtService>,
}

impl BlogGrpcService {
    pub fn new(
        auth: Arc<AuthService<PostgresUserRepository>>,
        blog: Arc<BlogService<PostgresPostRepository>>,
        jwt: Arc<JwtService>,
    ) -> Self {
        Self { auth, blog, jwt }
    }

    fn authenticated_user_id<T>(&self, request: &Request<T>) -> Result<i64, Status> {
        let token = request
            .metadata()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
            .map(|(_, token)| token.trim_start_matches(' '))
            .filter(|token| !token.is_empty())
            .ok_or_else(|| Status::unauthenticated("Bearer token required"))?;

        self.jwt
            .verify_token(token)
            .map(|claims| claims.user_id)
            .map_err(|_| Status::unauthenticated("invalid Bearer token"))
    }
}

#[tonic::async_trait]
impl GrpcBlogService for BlogGrpcService {
    async fn register(
        &self,
        request: Request<proto::RegisterRequest>,
    ) -> Result<Response<proto::AuthResponse>, Status> {
        let request = request.into_inner();
        let response = self
            .auth
            .register(RegisterRequest {
                username: request.username,
                email: request.email,
                password: request.password,
            })
            .await?;
        Ok(Response::new(response.into()))
    }

    async fn login(
        &self,
        request: Request<proto::LoginRequest>,
    ) -> Result<Response<proto::AuthResponse>, Status> {
        let request = request.into_inner();
        let response = self
            .auth
            .login(LoginRequest {
                username: request.username,
                password: request.password,
            })
            .await?;
        Ok(Response::new(response.into()))
    }

    async fn create_post(
        &self,
        request: Request<proto::CreatePostRequest>,
    ) -> Result<Response<proto::PostResponse>, Status> {
        let user_id = self.authenticated_user_id(&request)?;
        let request = request.into_inner();
        let post = self
            .blog
            .create_post(
                user_id,
                CreatePostRequest {
                    title: request.title,
                    content: request.content,
                },
            )
            .await?;
        Ok(Response::new(post.into()))
    }

    async fn get_post(
        &self,
        request: Request<proto::GetPostRequest>,
    ) -> Result<Response<proto::PostResponse>, Status> {
        let post = self.blog.get_post(request.into_inner().id).await?;
        Ok(Response::new(post.into()))
    }

    async fn update_post(
        &self,
        request: Request<proto::UpdatePostRequest>,
    ) -> Result<Response<proto::PostResponse>, Status> {
        let user_id = self.authenticated_user_id(&request)?;
        let request = request.into_inner();
        let post = self
            .blog
            .update_post(
                request.id,
                user_id,
                UpdatePostRequest {
                    title: request.title,
                    content: request.content,
                },
            )
            .await?;
        Ok(Response::new(post.into()))
    }

    async fn delete_post(
        &self,
        request: Request<proto::DeletePostRequest>,
    ) -> Result<Response<proto::DeletePostResponse>, Status> {
        let user_id = self.authenticated_user_id(&request)?;
        self.blog
            .delete_post(request.into_inner().id, user_id)
            .await?;
        Ok(Response::new(proto::DeletePostResponse {}))
    }

    async fn list_posts(
        &self,
        request: Request<proto::ListPostsRequest>,
    ) -> Result<Response<proto::ListPostsResponse>, Status> {
        let request = request.into_inner();
        let page = self.blog.list_posts(request.limit, request.offset).await?;
        Ok(Response::new(proto::ListPostsResponse {
            posts: page.posts.into_iter().map(proto::Post::from).collect(),
            total: page.total,
            limit: page.limit,
            offset: page.offset,
        }))
    }
}

impl From<DomainError> for Status {
    fn from(error: DomainError) -> Self {
        let code = match &error {
            DomainError::UserNotFound | DomainError::PostNotFound(_) => Code::NotFound,
            DomainError::UserAlreadyExists => Code::AlreadyExists,
            DomainError::InvalidCredentials => Code::Unauthenticated,
            DomainError::Forbidden => Code::PermissionDenied,
            DomainError::Validation(_) => Code::InvalidArgument,
            DomainError::Internal(_) => {
                tracing::error!(%error, "gRPC request failed");
                return Self::internal("internal server error");
            }
        };
        Self::new(code, error.to_string())
    }
}

impl From<AuthResponse> for proto::AuthResponse {
    fn from(response: AuthResponse) -> Self {
        let user = response.user;
        Self {
            token: response.token,
            user: Some(proto::User {
                id: user.id,
                username: user.username().to_owned(),
                email: user.email().to_owned(),
                created_at: Some(timestamp(user.created_at)),
            }),
        }
    }
}

impl From<Post> for proto::Post {
    fn from(post: Post) -> Self {
        Self {
            id: post.id,
            title: post.title,
            content: post.content,
            author_id: post.author_id,
            created_at: Some(timestamp(post.created_at)),
            updated_at: Some(timestamp(post.updated_at)),
        }
    }
}

impl From<Post> for proto::PostResponse {
    fn from(post: Post) -> Self {
        Self {
            post: Some(post.into()),
        }
    }
}

fn timestamp(value: DateTime<Utc>) -> Timestamp {
    Timestamp {
        seconds: value.timestamp(),
        nanos: value.timestamp_subsec_nanos() as i32,
    }
}

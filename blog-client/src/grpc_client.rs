use blog_proto::v1::{self as proto, blog_service_client::BlogServiceClient};
use chrono::{DateTime, Utc};
use tonic::{
    Request, Status,
    transport::{Channel, Error},
};

use crate::{AuthResponse, BlogClientError, ListPostsResponse, Post, User};

pub struct GrpcClient {
    client: BlogServiceClient<Channel>,
}

impl GrpcClient {
    pub async fn connect(address: String) -> Result<Self, Error> {
        let client = BlogServiceClient::connect(address).await?;
        Ok(Self { client })
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let request = Request::new(proto::RegisterRequest {
            username: username.to_owned(),
            email: email.to_owned(),
            password: password.to_owned(),
        });
        let response = self.client.register(request).await?;
        Ok(response.into_inner().try_into()?)
    }

    pub async fn login(
        &mut self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let request = Request::new(proto::LoginRequest {
            username: username.to_owned(),
            password: password.to_owned(),
        });
        let response = self.client.login(request).await?;
        Ok(response.into_inner().try_into()?)
    }

    pub async fn get_post(&mut self, id: i64) -> Result<Post, BlogClientError> {
        let request = Request::new(proto::GetPostRequest { id });
        let response = self.client.get_post(request).await?;
        let post = response
            .into_inner()
            .post
            .ok_or_else(|| Status::data_loss("missing post in response"))?;
        Ok(post.try_into()?)
    }

    pub async fn list_posts(
        &mut self,
        limit: Option<u32>,
        offset: u32,
    ) -> Result<ListPostsResponse, BlogClientError> {
        let request = Request::new(proto::ListPostsRequest { limit, offset });
        let response = self.client.list_posts(request).await?.into_inner();
        let posts = response
            .posts
            .into_iter()
            .map(Post::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ListPostsResponse {
            posts,
            total: response.total,
            limit: response.limit,
            offset: response.offset,
        })
    }
}

impl TryFrom<proto::AuthResponse> for AuthResponse {
    type Error = Status;

    fn try_from(response: proto::AuthResponse) -> Result<Self, Self::Error> {
        let user = response
            .user
            .ok_or_else(|| Status::data_loss("missing user in authentication response"))?;
        let timestamp = user
            .created_at
            .ok_or_else(|| Status::data_loss("missing user creation timestamp"))?;
        let created_at = parse_timestamp(timestamp.seconds, timestamp.nanos, "user creation")?;

        Ok(Self {
            token: response.token,
            user: User {
                id: user.id,
                username: user.username,
                email: user.email,
                created_at,
            },
        })
    }
}

impl TryFrom<proto::Post> for Post {
    type Error = Status;

    fn try_from(post: proto::Post) -> Result<Self, Self::Error> {
        let created_at = post
            .created_at
            .ok_or_else(|| Status::data_loss("missing post creation timestamp"))?;
        let updated_at = post
            .updated_at
            .ok_or_else(|| Status::data_loss("missing post update timestamp"))?;

        Ok(Self {
            id: post.id,
            title: post.title,
            content: post.content,
            author_id: post.author_id,
            created_at: parse_timestamp(created_at.seconds, created_at.nanos, "post creation")?,
            updated_at: parse_timestamp(updated_at.seconds, updated_at.nanos, "post update")?,
        })
    }
}

fn parse_timestamp(seconds: i64, nanos: i32, field: &str) -> Result<DateTime<Utc>, Status> {
    u32::try_from(nanos)
        .ok()
        .filter(|&nanos| nanos < 1_000_000_000)
        .and_then(|nanos| DateTime::<Utc>::from_timestamp(seconds, nanos))
        .ok_or_else(|| Status::data_loss(format!("invalid {field} timestamp")))
}

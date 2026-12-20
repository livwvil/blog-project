mod error;
mod grpc_client;
mod http_client;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub use error::{BlogClientError, HttpError};

use grpc_client::GrpcClient;
use http_client::HttpClient;

pub enum Transport {
    Http(String),
    Grpc(String),
}

pub struct BlogClient {
    transport: Transport,
    http_client: Option<HttpClient>,
    grpc_client: Option<GrpcClient>,
    token: Option<String>,
}

impl BlogClient {
    pub async fn new(transport: Transport) -> Result<Self, BlogClientError> {
        let (http_client, grpc_client) = match &transport {
            Transport::Http(address) => (Some(HttpClient::new(address)?), None),
            Transport::Grpc(address) => (None, Some(GrpcClient::connect(address.clone()).await?)),
        };

        Ok(Self {
            transport,
            http_client,
            grpc_client,
            token: None,
        })
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub fn get_token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .register(username, email, password)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .register(username, email, password)
                    .await
            }
        }?;
        self.set_token(response.token.clone());
        Ok(response)
    }

    pub async fn login(
        &mut self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .login(username, password)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .login(username, password)
                    .await
            }
        }?;
        self.set_token(response.token.clone());
        Ok(response)
    }

    pub async fn create_post(&mut self, title: &str, content: &str) -> Result<Post, BlogClientError> {
        let token = self.token.as_deref().ok_or(BlogClientError::Unauthorized)?;
        match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .create_post(token, title, content)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .create_post(token, title, content)
                    .await
            }
        }
    }

    pub async fn get_post(&mut self, id: i64) -> Result<Post, BlogClientError> {
        match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .get_post(id)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .get_post(id)
                    .await
            }
        }
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        title: Option<&str>,
        content: Option<&str>,
    ) -> Result<Post, BlogClientError> {
        let token = self.token.as_deref().ok_or(BlogClientError::Unauthorized)?;
        match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .update_post(token, id, title, content)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .update_post(token, id, title, content)
                    .await
            }
        }
    }

    pub async fn delete_post(&mut self, id: i64) -> Result<(), BlogClientError> {
        let token = self.token.as_deref().ok_or(BlogClientError::Unauthorized)?;
        match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .delete_post(token, id)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .delete_post(token, id)
                    .await
            }
        }
    }

    pub async fn list_posts(
        &mut self,
        limit: Option<u32>,
        offset: u32,
    ) -> Result<ListPostsResponse, BlogClientError> {
        match self.transport {
            Transport::Http(_) => {
                self.http_client
                    .as_ref()
                    .expect("HTTP client is initialized for HTTP transport")
                    .list_posts(limit, offset)
                    .await
            }
            Transport::Grpc(_) => {
                self.grpc_client
                    .as_mut()
                    .expect("gRPC client is initialized for gRPC transport")
                    .list_posts(limit, offset)
                    .await
            }
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ListPostsResponse {
    pub posts: Vec<Post>,
    pub total: i64,
    pub limit: u32,
    pub offset: u32,
}

use std::time::Duration;

use reqwest::{Client, Response, StatusCode};
use serde::{Deserialize, Serialize};

use crate::{AuthResponse, BlogClientError, HttpError, ListPostsResponse, Post};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Serialize)]
struct RegisterRequest<'a> {
    username: &'a str,
    email: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
struct LoginRequest<'a> {
    username: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
struct CreatePostRequest<'a> {
    title: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct UpdatePostRequest<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<&'a str>,
}

#[derive(Serialize)]
struct ListPostsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    offset: u32,
}

#[derive(Deserialize)]
struct ErrorBody {
    error: String,
}

pub struct HttpClient {
    client: Client,
    base_url: String,
}

impl HttpClient {
    pub fn new(address: &str) -> Result<Self, reqwest::Error> {
        let client = Client::builder().timeout(REQUEST_TIMEOUT).build()?;
        let base_url = address.trim_end_matches('/').to_owned();
        Ok(Self { client, base_url })
    }

    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let url = format!("{}/api/auth/register", self.base_url);
        let request = RegisterRequest {
            username,
            email,
            password,
        };
        let response = self.client.post(url).json(&request).send().await?;
        Ok(check_response(response).await?.json().await?)
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let url = format!("{}/api/auth/login", self.base_url);
        let request = LoginRequest { username, password };
        let response = self.client.post(url).json(&request).send().await?;
        Ok(check_response(response).await?.json().await?)
    }

    pub async fn create_post(
        &self,
        token: &str,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let url = format!("{}/api/posts", self.base_url);
        let response = self
            .client
            .post(url)
            .bearer_auth(token)
            .json(&CreatePostRequest { title, content })
            .send()
            .await?;
        Ok(check_response(response).await?.json().await?)
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, BlogClientError> {
        let url = format!("{}/api/posts/{id}", self.base_url);
        let response = self.client.get(url).send().await?;
        Ok(check_response(response).await?.json().await?)
    }

    pub async fn update_post(
        &self,
        token: &str,
        id: i64,
        title: Option<&str>,
        content: Option<&str>,
    ) -> Result<Post, BlogClientError> {
        let url = format!("{}/api/posts/{id}", self.base_url);
        let response = self
            .client
            .put(url)
            .bearer_auth(token)
            .json(&UpdatePostRequest { title, content })
            .send()
            .await?;
        Ok(check_response(response).await?.json().await?)
    }

    pub async fn delete_post(&self, token: &str, id: i64) -> Result<(), BlogClientError> {
        let url = format!("{}/api/posts/{id}", self.base_url);
        let response = self.client.delete(url).bearer_auth(token).send().await?;
        check_response(response).await?;
        Ok(())
    }

    pub async fn list_posts(
        &self,
        limit: Option<u32>,
        offset: u32,
    ) -> Result<ListPostsResponse, BlogClientError> {
        let url = format!("{}/api/posts", self.base_url);
        let response = self
            .client
            .get(url)
            .query(&ListPostsQuery { limit, offset })
            .send()
            .await?;
        Ok(check_response(response).await?.json().await?)
    }
}

async fn check_response(response: Response) -> Result<Response, BlogClientError> {
    let status = response.status();

    if status.is_success() {
        return Ok(response);
    }

    match status {
        StatusCode::BAD_REQUEST | StatusCode::CONFLICT => {
            let message = response
                .json::<ErrorBody>()
                .await
                .map(|body| body.error)
                .unwrap_or_else(|_| status.to_string());
            Err(BlogClientError::InvalidRequest(message))
        }
        _ => {
            response.error_for_status()?;
            Err(HttpError::UnexpectedHttpStatus(status).into())
        }
    }
}

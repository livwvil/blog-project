use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};

use crate::{AuthResponse, BlogClientError, HttpError};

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
        let client = Client::builder().build()?;
        let base_url = address.trim_end_matches('/').to_owned();
        Ok(Self { client, base_url })
    }

    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        self.authenticate(
            "register",
            &RegisterRequest {
                username,
                email,
                password,
            },
        )
        .await
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        self.authenticate("login", &LoginRequest { username, password })
            .await
    }

    async fn authenticate(
        &self,
        route: &str,
        request: &impl Serialize,
    ) -> Result<AuthResponse, BlogClientError> {
        let url = format!("{}/api/auth/{route}", self.base_url);
        let response = self.client.post(url).json(request).send().await?;
        let status = response.status();

        if status.is_success() {
            return Ok(response.json().await?);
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
}

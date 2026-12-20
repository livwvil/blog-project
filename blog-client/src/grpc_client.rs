use blog_proto::v1::{self as proto, blog_service_client::BlogServiceClient};
use chrono::{DateTime, Utc};
use tonic::{
    Request, Status,
    transport::{Channel, Error},
};

use crate::{AuthResponse, BlogClientError, User};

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
        let nanos = u32::try_from(timestamp.nanos)
            .ok()
            .filter(|&nanos| nanos < 1_000_000_000);
        let created_at = nanos
            .and_then(|nanos| DateTime::<Utc>::from_timestamp(timestamp.seconds, nanos))
            .ok_or_else(|| Status::data_loss("invalid user creation timestamp"))?;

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

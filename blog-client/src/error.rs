use reqwest::StatusCode;
use thiserror::Error;
use tonic::{Code, Status};

#[derive(Debug, Error)]
pub enum BlogClientError {
    #[error("HTTP request failed: {0}")]
    Http(#[source] reqwest::Error),
    #[error("gRPC request failed: {0}")]
    Grpc(#[source] Status),
    #[error("gRPC connection failed: {0}")]
    GrpcTransport(#[from] tonic::transport::Error),
    #[error("resource not found")]
    NotFound,
    #[error("authentication required or invalid credentials")]
    Unauthorized,
    #[error("permission denied")]
    Forbidden,
    #[error("invalid request: {0}")]
    InvalidRequest(String),
}

impl From<reqwest::Error> for BlogClientError {
    fn from(error: reqwest::Error) -> Self {
        match error.status() {
            Some(StatusCode::NOT_FOUND) => Self::NotFound,
            Some(StatusCode::UNAUTHORIZED) => Self::Unauthorized,
            Some(StatusCode::FORBIDDEN) => Self::Forbidden,
            Some(status @ (StatusCode::BAD_REQUEST | StatusCode::CONFLICT)) => {
                Self::InvalidRequest(status.to_string())
            }
            _ => Self::Http(error),
        }
    }
}

impl From<Status> for BlogClientError {
    fn from(status: Status) -> Self {
        match status.code() {
            Code::NotFound => Self::NotFound,
            Code::Unauthenticated => Self::Unauthorized,
            Code::PermissionDenied => Self::Forbidden,
            Code::InvalidArgument | Code::AlreadyExists => {
                Self::InvalidRequest(status.message().to_owned())
            }
            _ => Self::Grpc(status),
        }
    }
}

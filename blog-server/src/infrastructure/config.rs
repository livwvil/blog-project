use std::env::{self, VarError};

use anyhow::Context;

pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub grpc_host: String,
    pub grpc_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub cors_origins: Vec<String>,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".into())
            .parse()
            .context("invalid PORT")?;
        let grpc_host = env::var("GRPC_HOST").unwrap_or_else(|_| "0.0.0.0".into());
        let grpc_port = env::var("GRPC_PORT")
            .unwrap_or_else(|_| "50051".into())
            .parse()
            .context("invalid GRPC_PORT")?;
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET must be set")?;
        let cors_origins = match env::var("CORS_ORIGINS") {
            Ok(origins) => origins,
            Err(VarError::NotPresent) => String::new(),
            Err(error) => return Err(error).context("invalid CORS_ORIGINS"),
        };
        let cors_origins = cors_origins
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(str::to_owned)
            .collect();

        Ok(Self {
            host,
            port,
            grpc_host,
            grpc_port,
            database_url,
            jwt_secret,
            cors_origins,
        })
    }
}

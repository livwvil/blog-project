use anyhow::ensure;
use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: i64,
    pub username: String,
    pub exp: i64,
}

pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtService {
    pub fn new(secret: &str) -> anyhow::Result<Self> {
        ensure!(
            secret.trim().chars().count() >= 32,
            "JWT_SECRET must be at least 32 characters long"
        );

        Ok(Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes())?,
            decoding_key: DecodingKey::from_secret(secret.as_bytes())?,
        })
    }

    pub fn generate_token(
        &self,
        user_id: i64,
        username: &str,
    ) -> jsonwebtoken::errors::Result<String> {
        let claims = Claims {
            user_id,
            username: username.to_owned(),
            exp: (Utc::now() + TimeDelta::hours(24)).timestamp(),
        };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding_key)
    }

    pub fn verify_token(&self, token: &str) -> jsonwebtoken::errors::Result<Claims> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        validation.reject_tokens_expiring_in_less_than = 1;
        decode::<Claims>(token, &self.decoding_key, &validation).map(|data| data.claims)
    }
}

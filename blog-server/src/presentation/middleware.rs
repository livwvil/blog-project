use std::future::{Ready, ready};

use actix_web::{
    Error, FromRequest, HttpMessage, HttpRequest,
    dev::{Payload, ServiceRequest},
    error::ErrorInternalServerError,
    web,
};
use actix_web_httpauth::extractors::{
    AuthenticationError,
    bearer::{self, BearerAuth},
};

use crate::infrastructure::jwt::JwtService;

#[derive(Clone)]
pub struct AuthenticatedUser {
    pub user_id: i64,
    #[allow(dead_code)]
    pub username: String,
}

impl FromRequest for AuthenticatedUser {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let user = req.extensions().get::<Self>().cloned();
        ready(user.ok_or_else(|| ErrorInternalServerError("missing authenticated user")))
    }
}

pub async fn jwt_validator(
    req: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    let Some(jwt) = req.app_data::<web::Data<JwtService>>() else {
        tracing::error!("JWT service is missing from HTTP app data");
        return Err((ErrorInternalServerError("internal server error"), req));
    };

    let claims = match jwt.verify_token(credentials.token()) {
        Ok(claims) => claims,
        Err(_) => {
            let error = AuthenticationError::from(bearer::Config::default())
                .with_error(bearer::Error::InvalidToken);
            return Err((error.into(), req));
        }
    };

    req.extensions_mut().insert(AuthenticatedUser {
        user_id: claims.user_id,
        username: claims.username,
    });
    Ok(req)
}

use actix_web::{HttpResponse, web};
use actix_web_httpauth::middleware::HttpAuthentication;
use serde::Deserialize;

use crate::{
    application::{auth_service::AuthService, blog_service::BlogService},
    data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository},
    domain::{
        error::DomainError,
        post::{CreatePostRequest, UpdatePostRequest},
        user::{LoginRequest, RegisterRequest},
    },
};

use super::middleware::{AuthenticatedUser, jwt_validator};

#[derive(Deserialize)]
struct ListPostsQuery {
    limit: Option<u32>,
    #[serde(default)]
    offset: u32,
}

pub fn configure(config: &mut web::ServiceConfig) {
    config
        .service(
            web::scope("/auth")
                .route("/register", web::post().to(register))
                .route("/login", web::post().to(login)),
        )
        .service(
            web::resource("/posts")
                .route(web::get().to(list_posts))
                .route(
                    web::post()
                        .to(create_post)
                        .wrap(HttpAuthentication::bearer(jwt_validator)),
                ),
        )
        .service(
            web::resource("/posts/{id}")
                .route(web::get().to(get_post))
                .route(
                    web::put()
                        .to(update_post)
                        .wrap(HttpAuthentication::bearer(jwt_validator)),
                )
                .route(
                    web::delete()
                        .to(delete_post)
                        .wrap(HttpAuthentication::bearer(jwt_validator)),
                ),
        );
}

async fn register(
    auth: web::Data<AuthService<PostgresUserRepository>>,
    request: web::Json<RegisterRequest>,
) -> Result<HttpResponse, DomainError> {
    let response = auth.register(request.into_inner()).await?;
    Ok(HttpResponse::Created().json(response))
}

async fn login(
    auth: web::Data<AuthService<PostgresUserRepository>>,
    request: web::Json<LoginRequest>,
) -> Result<HttpResponse, DomainError> {
    let response = auth.login(request.into_inner()).await?;
    Ok(HttpResponse::Ok().json(response))
}

async fn create_post(
    blog: web::Data<BlogService<PostgresPostRepository>>,
    user: AuthenticatedUser,
    request: web::Json<CreatePostRequest>,
) -> Result<HttpResponse, DomainError> {
    let post = blog.create_post(user.user_id, request.into_inner()).await?;
    tracing::info!(
        user_id = user.user_id,
        username = %user.username,
        post_id = post.id,
        "post created"
    );
    Ok(HttpResponse::Created().json(post))
}

async fn get_post(
    blog: web::Data<BlogService<PostgresPostRepository>>,
    id: web::Path<i64>,
) -> Result<HttpResponse, DomainError> {
    let post = blog.get_post(id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(post))
}

async fn update_post(
    blog: web::Data<BlogService<PostgresPostRepository>>,
    user: AuthenticatedUser,
    id: web::Path<i64>,
    request: web::Json<UpdatePostRequest>,
) -> Result<HttpResponse, DomainError> {
    let post = blog
        .update_post(id.into_inner(), user.user_id, request.into_inner())
        .await?;
    tracing::info!(
        user_id = user.user_id,
        username = %user.username,
        post_id = post.id,
        "post updated"
    );
    Ok(HttpResponse::Ok().json(post))
}

async fn delete_post(
    blog: web::Data<BlogService<PostgresPostRepository>>,
    user: AuthenticatedUser,
    id: web::Path<i64>,
) -> Result<HttpResponse, DomainError> {
    let id = id.into_inner();
    blog.delete_post(id, user.user_id).await?;
    tracing::info!(
        user_id = user.user_id,
        username = %user.username,
        post_id = id,
        "post deleted"
    );
    Ok(HttpResponse::NoContent().finish())
}

async fn list_posts(
    blog: web::Data<BlogService<PostgresPostRepository>>,
    query: web::Query<ListPostsQuery>,
) -> Result<HttpResponse, DomainError> {
    let posts = blog.list_posts(query.limit, query.offset).await?;
    Ok(HttpResponse::Ok().json(posts))
}

mod application;
mod data;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use anyhow::Context;
use application::{auth_service::AuthService, blog_service::BlogService};
use data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository};
use infrastructure::config::AppConfig;
use infrastructure::database::{create_pool, run_migrations};
use infrastructure::jwt::JwtService;
use infrastructure::logging::init_logging;
use presentation::http_handlers;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::from_env()?;

    init_logging();

    let jwt = Arc::new(JwtService::new(&config.jwt_secret)?);

    let pool = create_pool(&config.database_url)
        .await
        .context("failed to connect to database")?;
    run_migrations(&pool)
        .await
        .context("failed to run database migrations")?;

    let users = Arc::new(PostgresUserRepository::new(pool.clone()));
    let posts = Arc::new(PostgresPostRepository::new(pool));
    let auth = Arc::new(AuthService::new(users, Arc::clone(&jwt)));
    let blog = Arc::new(BlogService::new(posts));
    let cors_origins = config.cors_origins;
    let address = (config.host.as_str(), config.port);

    let server = HttpServer::new(move || {
        let cors = build_cors(&cors_origins);
        App::new()
            .wrap(cors)
            .app_data(web::Data::from(Arc::clone(&auth)))
            .app_data(web::Data::from(Arc::clone(&blog)))
            .app_data(web::Data::from(Arc::clone(&jwt)))
            .service(web::scope("/api").configure(http_handlers::configure))
    })
    .bind(address)
    .context("failed to bind HTTP server")?
    .run();

    tracing::info!(host = address.0, port = address.1, "HTTP server started");
    server.await.context("HTTP server failed")
}

fn build_cors(cors_origins: &[String]) -> Cors {
    let mut cors = Cors::default()
        .allowed_methods(["GET", "POST", "PUT", "DELETE", "OPTIONS"])
        .allow_any_header()
        .max_age(3600);

    for origin in cors_origins {
        cors = cors.allowed_origin(origin);
    }

    cors
}

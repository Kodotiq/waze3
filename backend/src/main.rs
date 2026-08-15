mod config;
mod state;
mod models;
mod routes;
mod auth;

use axum::{
    routing::get,
    Router,
};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

use crate::{
    config::Config,
    state::AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
        )
        .init();

    let config = Config::from_env();

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    sqlx::migrate!()
        .run(&db)
        .await?;

    let state = AppState { db };

    let app = Router::new()
        .route("/health", get(health))
        .nest("/v1", routes::router())
        .with_state(state);

    let address =
        format!("{}:{}", config.host, config.port);

    let listener =
        TcpListener::bind(&address).await?;

    tracing::info!("Server running on http://{}", address);

    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> &'static str {
    "OK"
}
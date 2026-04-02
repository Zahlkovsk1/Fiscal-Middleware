mod config;
mod errors;
mod db;
mod routes;
mod auth;
mod middleware;

use config::Config;
use sqlx::PgPool;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Config,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env()
                .add_directive("fiscal_middleware=debug".parse().unwrap()),
        )
        .init();

    let config = Config::from_env();

    info!("Connecting to database...");
    let db = PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");
    info!("Database connected ✓");

    let state = AppState { db, config: config.clone() };

    let app = routes::create_router(state);

    let listener = tokio::net::TcpListener::bind(&config.listen_addr)
        .await
        .expect("Failed to bind to address");

    info!("Server listening on http://localhost:3000");

    axum::serve(listener, app)
        .await
        .expect("Server crashed");
}

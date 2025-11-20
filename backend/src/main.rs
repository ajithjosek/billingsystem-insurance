use axum::{
    routing::{get, post},
    Router,
    Json,
};
use serde::Serialize;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use sea_orm::{Database, DatabaseConnection};
use sea_orm_migration::MigratorTrait;
use std::env;
use dotenvy::dotenv;

mod entity;
mod migrator;
mod service;

#[tokio::main]
async fn main() {
    dotenv().ok();
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
    let conn = Database::connect(&db_url).await.expect("Failed to connect to database");

    // Run migrations
    migrator::Migrator::up(&conn, None).await.expect("Failed to run migrations");

    // Build our application with a route
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/invoices", post(service::billing::create_invoice))
        .route("/payments", post(service::payment::process_payment))
        .layer(TraceLayer::new_for_http())
        .with_state(conn);

    // Run it
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    version: String,
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: "0.1.0".to_string(),
    })
}

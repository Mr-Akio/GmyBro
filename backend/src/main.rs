mod auth;
mod config;
mod error;
mod models;
mod routes;
mod seed;

use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method},
    routing::{get, post, put},
    Router,
};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::net::SocketAddr;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
}

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gmybro_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env().expect("Failed to load configuration");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    seed::ensure_seeded(&pool)
        .await
        .expect("Failed to seed initial data");

    let cors = build_cors(&config.cors_origin);
    let port = config.port;
    let state = AppState { pool, config };

    let app = Router::new()
        .route("/api/health", get(routes::health::health_check))
        .route("/api/auth/unlock", post(routes::auth::unlock))
        .route("/api/routines", get(routes::routines::get_routines))
        .route("/api/routines", put(routes::routines::update_routines))
        .route("/api/workouts/today", get(routes::workouts::get_today_workout))
        .route("/api/workouts/logs", post(routes::workouts::upsert_workout_log))
        .route("/api/nutrition", get(routes::nutrition::get_nutrition_day))
        .route(
            "/api/nutrition/checklist",
            post(routes::nutrition::upsert_nutrition_checklist),
        )
        .route(
            "/api/nutrition/items",
            put(routes::nutrition::update_checklist_items),
        )
        .route("/api/weight", get(routes::weight::list_weights))
        .route("/api/weight", post(routes::weight::upsert_weight))
        .route("/api/stats/heatmap", get(routes::stats::get_heatmap))
        .route(
            "/api/ai/analyze-meal",
            post(routes::ai::analyze_meal).layer(DefaultBodyLimit::max(6 * 1024 * 1024)),
        )
        .route("/api/ai/recommend-plan", post(routes::ai::recommend_plan))
        .route("/api/sync", post(routes::sync::sync_all))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("GmyBro API listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app).await.expect("Server error");
}

fn build_cors(origin: &str) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    if origin.trim() == "*" {
        base.allow_origin(tower_http::cors::Any)
    } else {
        let origins: Vec<HeaderValue> = origin
            .split(',')
            .filter_map(|s| s.trim().parse::<HeaderValue>().ok())
            .collect();
        base.allow_origin(origins)
    }
}

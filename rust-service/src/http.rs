use axum::{extract::State, response::IntoResponse, routing::get, Router};
use prometheus::{Encoder, TextEncoder};
use sqlx::PgPool;
use std::sync::Arc;

use crate::observability::REGISTRY;

#[derive(Clone)]
pub struct HttpState {
    pub pool: PgPool,
    pub service_name: Arc<String>,
}

pub fn router(state: HttpState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/metrics", get(metrics))
        .with_state(state)
}

async fn healthz(State(state): State<HttpState>) -> impl IntoResponse {
    let _ = sqlx::query("SELECT 1").execute(&state.pool).await;
    format!("{}:ok", state.service_name)
}

async fn metrics() -> impl IntoResponse {
    let metric_families = REGISTRY.gather();
    let mut buffer = Vec::new();
    let encoder = TextEncoder::new();
    encoder
        .encode(&metric_families, &mut buffer)
        .expect("encode metrics");
    String::from_utf8(buffer).expect("metrics utf8")
}

use axum::{routing::get, Router};
use sqlx::MySqlPool;
use std::sync::Arc;

pub mod handlers;
pub mod models;
pub mod repository;

pub fn routes(pool: Arc<MySqlPool>) -> Router {
    Router::new()
        .route("/ping", get(handlers::ping))
        .with_state(pool)
}

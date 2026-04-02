use axum::{extract::State, Json};
use serde_json::{json, Value};
use crate::AppState;

pub async fn health_check(State(state): State<AppState>) -> Json<Value> {
    let db_ok = sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .is_ok();

    Json(json!({
        "status": "ok",
        "service": "fiscal-middleware",
        "version": "0.1.0",
        "database": if db_ok { "connected" } else { "error" },
        "ofd_mode": state.config.ofd_mode
    }))
}
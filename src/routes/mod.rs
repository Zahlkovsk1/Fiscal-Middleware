use crate::{AppState, middleware::require_auth};
use axum::{
    Router, middleware,
    routing::{get, post},
};

mod auth;
mod health;
mod receipts;
mod tenants;

pub fn create_router(state: AppState) -> Router {
    // Protected routes — require JWT
    let protected = Router::new()
        .route("/api/v1/tenants/{id}", get(tenants::get_tenant))
        .route("/api/v1/receipts", post(receipts::create_receipt))
        .route("/api/v1/receipts/{id}", get(receipts::get_receipt))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    // Public routes — no auth needed
    let public = Router::new()
        .route("/health", get(health::health_check))
        .route("/api/v1/auth/token", post(auth::login))
        .route("/api/v1/tenants", post(tenants::create_tenant));

    Router::new()
        .merge(public)
        .merge(protected)
        .with_state(state)
}

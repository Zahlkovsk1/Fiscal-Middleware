use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use crate::{auth::{self, hash_secret}, errors::AppError, AppState};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub api_key: String,
    pub api_secret: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: u64,
}

#[axum::debug_handler]
pub async fn login(State(state): State<AppState>, Json(req): Json<LoginRequest>,) -> Result<(StatusCode, Json<LoginResponse>), AppError> {

    let api_key_hash = hash_secret(&req.api_key);
    let api_secret_hash = hash_secret(&req.api_secret);

    // Look up tenant by api_key
    let tenant = sqlx::query!(
        r#"
        SELECT id, is_active
        FROM tenants
        WHERE api_key = $1 AND api_secret = $2
        "#,
        api_key_hash,
        api_secret_hash,
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthorized)?;

    // Reject inactive tenants
    if !tenant.is_active {
        return Err(AppError::Unauthorized);
    }

    // Create JWT token
    let token = auth::create_token(tenant.id, &state.config.jwt_secret)?;

    Ok((StatusCode::OK, Json(LoginResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in: 86400, // 24 hours in seconds
    })))
}
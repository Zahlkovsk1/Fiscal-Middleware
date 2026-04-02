use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use crate::{auth, errors::AppError, AppState};

pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Extract Bearer token from header
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Unauthorized)?;

    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::Unauthorized);
    }

    let token = &auth_header["Bearer ".len()..];

    // Verify the token and extract claims
    let claims = auth::verify_token(token, &state.config.jwt_secret)?;

    // Attach claims to request so handlers can access tenant_id
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}
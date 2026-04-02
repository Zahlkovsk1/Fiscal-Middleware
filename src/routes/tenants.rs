use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{auth::{hash_secret}, errors::AppError, AppState};



// What we return to the caller
#[derive(Debug, Serialize)]
pub struct TenantResponse {
    pub id: Uuid,
    pub name: String,
    pub inn: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CreateTenantResponse { 
      pub id: Uuid,
    pub name: String,
    pub inn: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    // Plain text — shown ONCE, never stored
    pub api_key: String,
    pub api_secret: String,
    pub warning: String,
}

// What the caller sends us
#[derive(Debug, Deserialize)]
pub struct CreateTenantRequest {
    pub name: String,
    pub inn: Option<String>,
}

#[axum::debug_handler]
pub async fn create_tenant( State(state): State<AppState>, Json(req): Json<CreateTenantRequest>,) -> Result<(StatusCode, Json<CreateTenantResponse>), AppError> {
    // Basic validation
    if req.name.trim().is_empty() {
        return Err(AppError::Validation("name cannot be empty".to_string()));
    }

    // Generate API credentials for this tenant
    let api_key = Uuid::new_v4().to_string();
    let api_secret = Uuid::new_v4().to_string();

    //Hashing 
    let api_key_hash = hash_secret(&api_key);
    let api_secret_hash = hash_secret(&api_secret);

    let tenant = sqlx::query_as!(
        TenantResponse,
        r#"
        INSERT INTO tenants (name, inn, api_key, api_secret)
        VALUES ($1, $2, $3, $4)
        RETURNING id, name, inn, is_active, created_at
        "#,
        req.name.trim(),
        req.inn,
        api_key_hash,
        api_secret_hash,
    )
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(CreateTenantResponse{
     id: tenant.id,
        name: tenant.name,
        inn: tenant.inn,
        is_active: tenant.is_active,
        created_at: tenant.created_at,
        api_key,        // return plain text ONCE
        api_secret,     // return plain text ONCE
        warning: "Save these credentials — they will never be shown again.".to_string(),
    })))
}

#[axum::debug_handler]
pub async fn get_tenant( State(state): State<AppState>,Path(id): Path<Uuid>,) -> Result<Json<TenantResponse>, AppError> {
    let tenant = sqlx::query_as!(
        TenantResponse,
        r#"
        SELECT id, name, inn, is_active, created_at
        FROM tenants
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Tenant {} not found", id)))?;

    Ok(Json(tenant))
}
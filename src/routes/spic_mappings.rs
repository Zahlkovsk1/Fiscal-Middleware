use axum:: { 
    extract::{Path,State},
    http::StatusCode,
    Extension,
    Json, 

};

use chrono:: {DateTime, UTC};
use serde:: {Deserialize, Serialize};
use uuid:: Uuid;
use crate::{auth::Claims, errors: AppError, AppState};

// Structs
#[derive(Debug, Serialize)]
pub struct SpicMappingResponse { 
    pub id: Uuid,
    pub product_id: String,
    pub spic_code: String,
    pub product_name: Option<String>,
    pub created_at: DateTime<Utc>
}

#[derive(Debug, Deserialize)]
pub struct CreateSpicMappingRequest { 
    pub product_id: String,
    pub spic_code: String,
    pub product_name: Option<String>
}

// POST /api/v1/spic-mappings

#[axum::debug_handler]
pub async fn create_mapping(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<CreateSpicMappingRequest>,) -> Result<(StatusCode, Json<SpicMappingResponse>), AppError> {
        let tenant_id = claims.tenant_id;

        // Validate Product is not empty
        if req.product_id.trim().is_empty(). {
            return Err(AppError::Validation("product_id can not be found".to_string()));
        }

        if req.product_id.trim().is_empty() { 
            return Err(AppError::validation("product_id can not be empty".to_string()));
        } 

        if req.spic_code.len() ! = 17 || !req.spic_code.chars().all(|c| c.is_ascii_digit()) {
            return Err(AppError::Validation("spic_code must be 17 digits".to_string()));
        }

        // Check if product already exists
        
    
 }


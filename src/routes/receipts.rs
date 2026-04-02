use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;
use crate::{auth::Claims, errors::AppError, AppState};

// Input structs ( POS/ERP sends )

#[derive(Debug, Deserialize)]
pub struct CreateReceiptRequest {
    pub external_id: Option<String>,
    pub idempotency_key: Option<String>,
    pub items: Vec<ReceiptItemRequest>,
    pub payment: PaymentRequest,
    pub total: i64, // in tiyin
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ReceiptItemRequest {
    pub name: String,
    pub product_id: String,   // tenant's internal product ID
    pub spic_code: Option<String>, // 17-digit MXIK
    pub barcode: Option<String>,   // Shtrix kodi
    pub label: Option<String>,     // Markirovka code
    pub quantity: f64,
    pub price: i64,   // per unit, in tiyin
    pub vat_rate: i32, // e.g. 12 for 12%
    pub unit: Option<String>, // e.g. "dona", "kg", "l"
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PaymentRequest {
    pub cash: i64,
    pub card: i64,
    pub other: i64,
}

// ─ Output structs

#[derive(Debug, Serialize)]
pub struct ReceiptResponse {
    pub id: Uuid,
    pub external_id: Option<String>,
    pub status: String,
    pub fiscal_sign: Option<String>,
    pub qr_code_url: Option<String>,
    pub receipt_number: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub message: Option<String>,
}

// Handlers

#[axum::debug_handler]
pub async fn create_receipt(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<CreateReceiptRequest>,
) -> Result<(StatusCode, Json<ReceiptResponse>), AppError> {
    let tenant_id = claims.tenant_id;

    // Step 1: Validate
    if req.items.is_empty() {
        return Err(AppError::Validation("items cannot be empty".to_string()));
    }

    if req.total <= 0 {
        return Err(AppError::Validation("total must be greater than 0".to_string()));
    }

    let payment_sum = req.payment.cash + req.payment.card + req.payment.other;
    if payment_sum != req.total {
        return Err(AppError::Validation(format!(
            "payment sum ({}) does not match total ({})",
            payment_sum, req.total
        )));
    }

    // Step 2: Idempotency check
    if let Some(ref key) = req.idempotency_key {
        let existing = sqlx::query!(
            "SELECT id, status FROM receipts WHERE tenant_id = $1 AND idempotency_key = $2",
            tenant_id,
            key
        )
        .fetch_optional(&state.db)
        .await?;

        if let Some(row) = existing {
            return Err(AppError::Validation(format!(
                "Duplicate receipt — idempotency key already used. Receipt id: {}",
                row.id
            )));
        }
    }

    // Step 3: Resolve SPIC codes 
    let mut enriched_items = req.items.clone();
    for item in enriched_items.iter_mut() {
        if item.spic_code.is_none() {
            // Look up SPIC from tenant's mapping table
            let mapping = sqlx::query!(
                "SELECT spic_code FROM spic_mappings WHERE tenant_id = $1 AND product_id = $2",
                tenant_id,
                item.product_id
            )
            .fetch_optional(&state.db)
            .await?;

            item.spic_code = mapping.map(|m| m.spic_code);
        }
    }

    // Step 4: Persist as 'pending'
    let raw_input = serde_json::to_value(&req.items)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let enriched_data = serde_json::to_value(&enriched_items)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let expires_at = Utc::now() + chrono::Duration::hours(24);

    let receipt = sqlx::query!(
        r#"
        INSERT INTO receipts (
            tenant_id, external_id, idempotency_key,
            status, raw_input, enriched_data, expires_at
        )
        VALUES ($1, $2, $3, 'pending', $4, $5, $6)
        RETURNING id, status, external_id, fiscal_sign,
                  qr_code_url, receipt_number, created_at, expires_at
        "#,
        tenant_id,
        req.external_id,
        req.idempotency_key,
        raw_input,
        enriched_data,
        expires_at,
    )
    .fetch_one(&state.db)
    .await?;

    // Step 5: Mock fiscal signing + OFD submission
    let (fiscal_sign, qr_code_url, receipt_number, final_status) =
        if state.config.ofd_mode == "mock" {
            mock_fiscal_sign(receipt.id)
        } else {
            // Real OFD integration goes here in Phase 2
            return Err(AppError::Internal("Real OFD not yet implemented".to_string()));
        };

    // Step 6: Update receipt with fiscal response 
    sqlx::query!(
        r#"
        UPDATE receipts
        SET status = $1,
            fiscal_sign = $2,
            qr_code_url = $3,
            receipt_number = $4,
            submitted_at = now()
        WHERE id = $5
        "#,
        final_status,
        fiscal_sign,
        qr_code_url,
        receipt_number,
        receipt.id,
    )
    .execute(&state.db)
    .await?;

    // Step 7: audit log
    sqlx::query!(
        r#"
        INSERT INTO audit_log (receipt_id, tenant_id, action, details)
        VALUES ($1, $2, 'submitted', $3)
        "#,
        receipt.id,
        tenant_id,
        json!({ "mode": state.config.ofd_mode, "status": final_status })
    )
    .execute(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(ReceiptResponse {
        id: receipt.id,
        external_id: receipt.external_id,
        status: final_status,
        fiscal_sign: Some(fiscal_sign),
        qr_code_url: Some(qr_code_url),
        receipt_number: Some(receipt_number),
        created_at: receipt.created_at,
        expires_at: receipt.expires_at,
        message: Some("Receipt fiscalized successfully (mock mode)".to_string()),
    })))
}

#[axum::debug_handler]
pub async fn get_receipt(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<ReceiptResponse>, AppError> {
    let tenant_id = claims.tenant_id;

    let receipt = sqlx::query!(
        r#"
        SELECT id, external_id, status, fiscal_sign,
               qr_code_url, receipt_number, created_at, expires_at
        FROM receipts
        WHERE id = $1 AND tenant_id = $2
        "#,
        id,
        tenant_id
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Receipt {} not found", id)))?;

    Ok(Json(ReceiptResponse {
        id: receipt.id,
        external_id: receipt.external_id,
        status: receipt.status,
        fiscal_sign: receipt.fiscal_sign,
        qr_code_url: receipt.qr_code_url,
        receipt_number: receipt.receipt_number,
        created_at: receipt.created_at,
        expires_at: receipt.expires_at,
        message: None,
    }))
}

// Mock fiscal signing
// Simulates what the real NIC Fiscal Module + OFD response


fn mock_fiscal_sign(receipt_id: Uuid) -> (String, String, String, String) {
    let fiscal_sign = format!("{:X}", receipt_id.as_u128() & 0xFFFFFFFFFFFFFF);
    let receipt_number = format!("{:08}", receipt_id.as_u128() % 100_000_000);
    let qr_code_url = format!(
        "https://ofd.uz/receipt/{}?sign={}",
        receipt_number, fiscal_sign
    );
    let status = "submitted".to_string();

    (fiscal_sign, qr_code_url, receipt_number, status)
}
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::errors::AppError;
use ring::digest::{digest, SHA256};


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, // tenant ID
    pub tenant_id: Uuid,
    pub exp: usize,  // expiration timestamp
    pub iat: usize,  // issued at timestamp
}

pub fn create_token(tenant_id:Uuid, jwt_secret: &str) -> Result<String, AppError> {
    let now = Utc::now();

    let expiration = now + Duration::hours(24); // token valid for 24 hours

    let claims = Claims {
        sub: tenant_id.to_string(),
        tenant_id,
        exp: expiration.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    encode (
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to create token: {}", e)))

}

pub fn verify_token(token: &str, jwt_secret:&str) -> Result<Claims, AppError> { 
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::default(),


    )
    .map(|data| data.claims)
    .map_err(|e| AppError::Unauthorized)
}

pub fn hash_secret(input: &str) -> String { 
    let hash = digest(&SHA256, input.as_bytes());
    hex::encode(hash.as_ref())
}
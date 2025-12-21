use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct IdempotencyRecord {
    pub idempotency_key: String,
    pub account_id: Uuid,
    pub endpoint: String,
    pub request_body_hash: String,
    pub transaction_id: Option<Uuid>,
    pub response_status_code: i32,
    pub response_body: serde_json::Value,
}

#[derive(Clone)]
pub struct IdempotencyContext {
    pub key: String,
    pub endpoint: String,
    pub body_hash: String,
}
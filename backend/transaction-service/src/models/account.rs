use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Balance {
    balance: f32,
}

impl Balance {
    pub fn new(balance: f32) -> Self {
        Self { balance }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateAccountParams {
    pub id: Uuid,
    pub business_name: String,
    pub email: String,
    pub phone_number: Option<String>,
    pub password_hash: String,
}

#[derive(Debug, Serialize, Deserialize)]

pub struct CreateApiKeyParams {
    pub id: Uuid,
    pub account_id: Uuid,
    pub key_hash: String,
    pub key_prefix: String,
}

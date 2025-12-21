use crate::controller::response::ApiResponse;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct SignupRequest {
    #[validate(length(min = 2, max = 255))]
    #[schema(example = "Dodo Payments Ltd.")]
    pub business_name: String,

    #[validate(email)]
    #[schema(example = "billing@dodo.com")]
    pub email: String,

    #[validate(length(min = 2, max = 128))]
    #[schema(example = "SecurePass123!")]
    pub password: String,

    #[validate(custom(function = "validate_phone"))]
    #[schema(example = "+919999999999")]
    pub phone_number: String,
}

fn validate_phone(phone: &str) -> Result<(), ValidationError> {
    if phone.starts_with('+') && phone.len() >= 10 {
        Ok(())
    } else {
        Err(ValidationError::new("invalid_phone"))
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Default)]
pub struct SignupResponse {
    #[schema(example = "eyJLdfjhdfnmlkadlkjh...")]
    pub access_token: String,

    #[schema(example = "bearer")]
    pub token_type: String,

    #[schema(example = 3600)]
    pub expires_in: u32,

    pub account: AccountInfo,

    pub api_key: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    #[validate(email)]
    #[schema(example = "billing@dodo.com")]
    pub email: String,

    #[validate(length(min = 1))]
    #[schema(example = "SecurePass123!")]
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Default)]
pub struct LoginResponse {
    #[schema(example = "eyJLdfjhdfnmlkadlkjh...")]
    pub access_token: String,

    #[schema(example = "bearer")]
    pub token_type: String,

    #[schema(example = 3600)]
    pub expires_in: u32,

    pub account: AccountInfo,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Default)]
pub struct AccountInfo {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub id: Uuid,

    #[schema(example = "Acme Corporation")]
    pub business_name: String,

    #[schema(example = "billing@acme.com")]
    pub email: String,

    #[schema(example = "1000.00")]
    pub balance: String,
}

#[derive(Debug, Default)]
pub struct Account {
    pub id: Uuid,
    pub business_name: String,
    pub email: String,
    pub phone_number: Option<String>,
    pub password_hash: String,
    pub balance: rust_decimal::Decimal,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
    pub correlation_id: Option<String>,
    pub trace_id: Option<String>,
}

impl From<Account> for AccountInfo {
    fn from(account: Account) -> Self {
        let Account {
            id,
            business_name,
            email,
            balance,
            ..
        } = account;
        Self {
            id,
            business_name,
            email,
            balance: balance.to_string(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, ToSchema, Default)]
pub struct AccountApiResponse {
    pub id: Uuid,
    pub business_name: String,
    pub email: String,
    pub phone_number: Option<String>,
    pub balance: f32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Account> for AccountApiResponse {
    fn from(account: Account) -> Self {
        let Account {
            id,
            business_name,
            email,
            phone_number,
            balance,
            created_at,
            updated_at,
            ..
        } = account;
        let created_at = created_at.to_string();
        let updated_at = updated_at.to_string();
        let balance = balance.to_f32().expect("Could not convert balance to f32");
        AccountApiResponse {
            id,
            business_name,
            email,
            phone_number,
            balance,
            created_at,
            updated_at,
        }
    }
}

impl From<AccountApiResponse> for ApiResponse<AccountApiResponse> {
    fn from(account: AccountApiResponse) -> Self {
        let response = ApiResponse::new("Account details", Some(account));
        response
    }
}

impl From<Vec<AccountApiResponse>> for ApiResponse<Vec<AccountApiResponse>> {
    fn from(accounts: Vec<AccountApiResponse>) -> Self {
        ApiResponse::new("Account details", Some(accounts))
    }
}

/// Result of API key generation
pub struct ApiKeyGeneration {
    /// The plaintext API key to return to the user (only shown once)
    pub api_key: String,
    /// SHA-256 hash of the API key for database storage
    pub key_hash: String,
    /// First 8 characters of the signature for indexing
    pub key_prefix: String,
}
pub type ApiKey = String;

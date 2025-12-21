use crate::controller::response::ApiResponse;
use chrono::NaiveDateTime;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub struct Transaction {
    pub id: Uuid,
    pub from_account_id: Option<Uuid>,
    pub to_account_id: Option<Uuid>,
    pub amount: rust_decimal::Decimal,
    pub transaction_type: String,
    pub description: Option<String>,
    pub created_at: NaiveDateTime,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct TransactionSerializable {
    pub id: Uuid,
    pub from_account_id: Option<Uuid>,
    pub to_account_id: Option<Uuid>,
    pub amount: f32,
    pub transaction_type: String,
    pub description: Option<String>,
    pub created_at: String,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}

impl From<Transaction> for TransactionSerializable {
    fn from(transaction: Transaction) -> Self {
        let Transaction {
            id,
            from_account_id,
            to_account_id,
            amount,
            transaction_type,
            description,
            created_at,
            correlation_id,
            trace_id,
        } = transaction;
        let created_at = created_at.to_string();
        let amount = amount.to_f32().expect("Could not convert amount to f32");
        TransactionSerializable {
            id,
            from_account_id,
            to_account_id,
            amount,
            transaction_type,
            description,
            created_at,
            correlation_id,
            trace_id,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TransactionContext {
    Admin,
    User(Uuid),
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreditRequest {
    pub to_account_id: Uuid,
    pub amount: f32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AccountUpdate {
    pub id: Uuid,
    pub balance: rust_decimal::Decimal,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreditResponse {
    pub id: Uuid,
    pub balance: rust_decimal::Decimal,
    pub transaction_id: Uuid,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}

impl From<(Uuid, AccountUpdate)> for CreditResponse {
    fn from(
        (
            transaction_id,
            AccountUpdate {
                id,
                balance,
                trace_id,
                correlation_id,
            },
        ): (Uuid, AccountUpdate),
    ) -> Self {
        CreditResponse {
            id,
            balance,
            transaction_id,
            trace_id,
            correlation_id,
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct CreditApiResponse {
    pub id: Uuid,
    pub balance: f32,
    pub transaction_id: Uuid,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}

impl From<CreditResponse> for CreditApiResponse {
    fn from(response: CreditResponse) -> Self {
        let CreditResponse {
            id,
            balance,
            transaction_id,
            correlation_id,
            trace_id,
        } = response;
        let balance = balance.to_f32().expect("Could not convert balance to f32");
        CreditApiResponse {
            id,
            balance,
            transaction_id,
            correlation_id,
            trace_id,
        }
    }
}

impl From<CreditApiResponse> for ApiResponse<CreditApiResponse> {
    fn from(response: CreditApiResponse) -> Self {
        ApiResponse::new("Credit Successful", Some(response))
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DebitRequest {
    pub from_account_id: Uuid,
    pub amount: f32,
}

#[derive(Debug, Serialize)]
pub struct DebitResponse {
    pub id: Uuid,
    pub balance: rust_decimal::Decimal,
    pub transaction_id: Uuid,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DebitApiResponse {
    pub id: Uuid,
    pub balance: f32,
    pub transaction_id: Uuid,
    pub trace_id: Option<String>,
    pub correlation_id: Option<String>,
}
impl From<DebitResponse> for DebitApiResponse {
    fn from(response: DebitResponse) -> Self {
        let DebitResponse {
            id,
            balance,
            transaction_id,
            trace_id,
            correlation_id,
        } = response;
        let balance = balance.to_f32().expect("Could not convert balance to f32");
        DebitApiResponse {
            id,
            balance,
            transaction_id,
            trace_id,
            correlation_id,
        }
    }
}

impl From<(Uuid, AccountUpdate)> for DebitResponse {
    fn from(
        (
            transaction_id,
            AccountUpdate {
                id,
                balance,
                correlation_id,
                trace_id,
            },
        ): (Uuid, AccountUpdate),
    ) -> Self {
        DebitResponse {
            id,
            balance,
            transaction_id,
            trace_id,
            correlation_id,
        }
    }
}

impl From<DebitApiResponse> for ApiResponse<DebitApiResponse> {
    fn from(response: DebitApiResponse) -> Self {
        ApiResponse::new("Debit Successful", Some(response))
    }
}

//add validation amount shall always be positive
#[derive(Debug, Deserialize, ToSchema)]
pub struct TransferRequest {
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub amount: f32,
}

#[derive(Debug, Serialize)]
pub struct TransferResponse {
    pub transaction_id: Uuid,
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub from_balance: rust_decimal::Decimal,
    pub to_balance: rust_decimal::Decimal,
}
#[derive(Debug, Serialize)]
pub struct TransferApiResponse {
    pub transaction_id: Uuid,
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub from_balance: f32,
    pub to_balance: f32,
}

impl From<TransferResponse> for TransferApiResponse {
    fn from(response: TransferResponse) -> Self {
        let TransferResponse {
            transaction_id,
            from_account_id,
            to_account_id,
            from_balance,
            to_balance,
        } = response;
        let from_balance = from_balance
            .to_f32()
            .expect("Could not convert balance to f32");
        let to_balance = to_balance
            .to_f32()
            .expect("Could not convert balance to f32");
        TransferApiResponse {
            transaction_id,
            from_account_id,
            to_account_id,
            from_balance,
            to_balance,
        }
    }
}
impl From<TransferApiResponse> for ApiResponse<TransferApiResponse> {
    fn from(response: TransferApiResponse) -> Self {
        ApiResponse::new("Transfer Successful", Some(response))
    }
}

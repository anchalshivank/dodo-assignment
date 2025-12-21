use crate::controller::response::ApiResponse;
use crate::error::AppError;
use crate::models::idempotency::IdempotencyContext;
use crate::models::transaction::TransactionContext;
use crate::models::transaction::*;
use crate::models::{ErrorResponse, RequestContext};
use crate::state::AppState;
use axum::extract::{Extension, State};
use axum::response::IntoResponse;
use axum::Json;
use reqwest::StatusCode;
use tracing_attributes::instrument;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/api/v1/user/transactions/credit",
    request_body = CreditRequest,
    responses(
        (status = 200, description = "Credit successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "User Transactions"
)]
#[instrument(
    skip(state, idempotency_ctx),

    fields(account_id = %account_id)
)]
pub async fn user_credit(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
    idempotency_ctx: Option<Extension<IdempotencyContext>>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<CreditRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .credit(TransactionContext::User(account_id), payload,ctx)
        .await?;
    let transaction_id = response.transaction_id;
    let response = ApiResponse::new("Credit successful", Some(response));
    if let Some(Extension(idempotency_ctx)) = idempotency_ctx {
        let response_json = serde_json::to_value(&response)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        state.services().idempotency_service().save_idempotent_response(
            account_id,
            &idempotency_ctx,
            Some(transaction_id),
            StatusCode::OK.as_u16(),
            response_json,
        ).await?;
    }


    Ok(response)
}

#[utoipa::path(
    post,
    path = "/api/v1/user/transactions/debit",
    request_body = DebitRequest,
    responses(
        (status = 200, description = "Debit successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "User Transactions"
)]
#[instrument(
    skip(state, idempotency_ctx),
    fields(account_id = %account_id)
)]
pub async fn user_debit(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
    idempotency_ctx: Option<Extension<IdempotencyContext>>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<DebitRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .debit(TransactionContext::User(account_id), payload, ctx)
        .await?;
    let transaction_id = response.transaction_id;
    let response = ApiResponse::new("Debit successful", Some(response));
    if let Some(Extension(idempotency_ctx)) = idempotency_ctx {
        let response_json = serde_json::to_value(&response)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        state.services().idempotency_service().save_idempotent_response(
            account_id,
            &idempotency_ctx,
            Some(transaction_id),
            StatusCode::OK.as_u16(),
            response_json,
        ).await?;
    }
    Ok(response)
}

#[utoipa::path(
    post,
    path = "/api/v1/user/transactions/transfer",
    request_body = TransferRequest,
    responses(
        (status = 200, description = "Transfer successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "User Transactions"
)]
#[instrument(
    skip(state, idempotency_ctx),
    fields(account_id = %account_id)
)]
pub async fn user_transfer(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
    idempotency_ctx: Option<Extension<IdempotencyContext>>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<TransferRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .transfer(TransactionContext::User(account_id), payload, ctx)
        .await?;
    let transaction_id = response.transaction_id;
    let response = ApiResponse::new("Transfer successful", Some(response));
    if let Some(Extension(idempotency_ctx)) = idempotency_ctx {
        let response_json = serde_json::to_value(&response)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        state.services().idempotency_service().save_idempotent_response(
            account_id,
            &idempotency_ctx,
            Some(transaction_id),
            StatusCode::OK.as_u16(),
            response_json,
        ).await?;
    }
    Ok(response)
}

#[utoipa::path(
    get,
    path = "/api/v1/user/transactions/history",
    responses(
        (status = 200, description = "Transaction history", body = Vec<TransactionSerializable>),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "User Transactions"
)]
#[instrument(
    skip(state),
    fields(account_id = %account_id)
)]
pub async fn history(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .history(account_id)
        .await?;
    Ok(ApiResponse::new("History successful", Some(response)))
}

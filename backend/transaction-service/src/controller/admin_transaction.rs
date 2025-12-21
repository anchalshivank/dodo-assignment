use crate::controller::response::ApiResponse;
use crate::error::AppError;
use crate::models::transaction::*;
use crate::state::AppState;
use axum::extract::State;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use tracing_attributes::instrument;
use crate::models::{ErrorResponse, RequestContext};

#[utoipa::path(
    post,
    path = "/api/v1/admin/transactions/credit",
    request_body = CreditRequest,
    responses(
        (status = 200, description = "Credit successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "Admin Transactions"
)]
#[instrument(
    skip(state),
    fields(request = ?request),
)]
pub async fn admin_credit(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Json(request): Json<CreditRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .credit(TransactionContext::Admin, request, ctx)
        .await?;
    Ok(ApiResponse::new("Credit successful", Some(response)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/transactions/debit",
    request_body = DebitRequest,
    responses(
        (status = 200, description = "Debit successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "Admin Transactions"
)]
#[instrument(
    skip(state),
    fields(request = ?request),
)]
pub async fn admin_debit(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Json(request): Json<DebitRequest>
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .debit(TransactionContext::Admin, request,ctx)
        .await?;
    Ok(ApiResponse::new("Debit successful", Some(response)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/transactions/transfer",
    request_body = TransferRequest,
    responses(
        (status = 200, description = "Transfer successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("api_key" = [])),
    tag = "Admin Transactions"
)]
#[instrument(
    skip(state),
    fields(request = ?request),
)]
pub async fn admin_transfer(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Json(request): Json<TransferRequest>,

) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .transaction_service()
        .transfer(TransactionContext::Admin, request,ctx)
        .await?;
    Ok(ApiResponse::new("Transfer successful", Some(response)))
}

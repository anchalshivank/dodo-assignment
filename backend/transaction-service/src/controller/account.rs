use crate::controller::response::ApiResponse;
use crate::error::AppError;
use crate::models::auth::AccountApiResponse;
use crate::models::ErrorResponse;
use crate::state::AppState;
use axum::extract::{Extension, State};
use axum::response::IntoResponse;
use tracing_attributes::instrument;
use uuid::Uuid;

///
/// Returns the current balance for the authenticated account.
/// The account is identified from the JWT token.
#[utoipa::path(
    get,
    path = "/api/v1/accounts/balance",
    responses(
        (status = 200, description = "Balance retrieved successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Accounts"
)]
pub async fn balance(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .account_service()
        .get_balance(account_id)
        .await
        .map_err(AppError::from)?;
    Ok(ApiResponse::new("Balance fetched", Some(response)))
}

///
/// Returns detailed information about the authenticated account.
/// The account is identified from the JWT token.
#[utoipa::path(
    get,
    path = "/api/v1/accounts/me",
    responses(
        (status = 200, description = "Account details retrieved", body = AccountApiResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Accounts"
)]
#[instrument(
    skip(state),
    fields(account_id = %account_id)
)]
pub async fn account(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .account_service()
        .get_account(account_id)
        .await
        .map_err(AppError::from)?;
    let response: ApiResponse<AccountApiResponse> = response.into();
    Ok(response)
}

/// Get all accounts (Admin only - for now available to all authenticated users)
///
/// Returns a list of all accounts in the system.
#[utoipa::path(
    get,
    path = "/api/v1/accounts/all",
    responses(
        (status = 200, description = "All accounts retrieved", body = Vec<AccountApiResponse>),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Accounts"
)]
#[instrument(skip(state))]
pub async fn accounts(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let response: ApiResponse<Vec<AccountApiResponse>> = state
        .services()
        .account_service()
        .get_all_accounts()
        .await
        .map_err(AppError::from)?
        .into();
    Ok(response)
}

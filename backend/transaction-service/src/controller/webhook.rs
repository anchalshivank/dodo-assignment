use crate::controller::response::ApiResponse;
use crate::error::AppError;
use crate::models::webhook::{RegisterWebhookRequest, WebhookListResponse, WebhookResponse};
use crate::models::{CorrelationId, ErrorResponse, RequestContext};
use crate::state::AppState;
use axum::extract::{Extension, Path, State};
use axum::response::IntoResponse;
use axum::Json;
use tracing_attributes::instrument;
use uuid::Uuid;

/// Register a new webhook endpoint
///
/// Registers a webhook URL that will receive notifications for transaction events.
/// The webhook will be called with a POST request containing the transaction details.
#[utoipa::path(
    post,
    path = "/api/v1/webhooks",
    request_body = RegisterWebhookRequest,
    responses(
        (status = 201, description = "Webhook registered successfully", body = WebhookResponse),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Webhooks"
)]
#[instrument(
    skip(state),
    fields(account_id = %account_id, request= ?request),
)]
pub async fn register_webhook(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
    Extension(ctx): Extension<RequestContext>,
    Json(request): Json<RegisterWebhookRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .webhook_service()
        .register(account_id, request, ctx)
        .await?;

    Ok(
        ApiResponse::new("Webhook registered successfully", Some(response))
            .with_status(axum::http::StatusCode::CREATED),
    )
}

/// Get all webhooks for the authenticated account
///
/// Returns a list of all webhook endpoints registered for the current account.
#[utoipa::path(
    get,
    path = "/api/v1/webhooks",
    responses(
        (status = 200, description = "List of webhooks", body = WebhookListResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Webhooks"
)]
#[instrument(
    skip(state),
    fields(account_id = %account_id),
)]
pub async fn get_webhooks(
    State(state): State<AppState>,
    Extension(correlation_id): Extension<CorrelationId>,
    Extension(account_id): Extension<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .webhook_service()
        .get_webhooks(account_id)
        .await?;

    Ok(ApiResponse::new(
        "Webhooks retrieved successfully",
        Some(response),
    ))
}

/// Delete a webhook endpoint
///
/// Removes a webhook endpoint. After deletion, no further notifications
/// will be sent to this URL.
#[utoipa::path(
    delete,
    path = "/api/v1/webhooks/{webhook_id}",
    params(
        ("webhook_id" = Uuid, Path, description = "Webhook ID to delete")
    ),
    responses(
        (status = 200, description = "Webhook deleted successfully"),
        (status = 404, description = "Webhook not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Webhooks"
)]
#[instrument(
    skip(state),
    fields(account_id = %account_id, webhook_id = %webhook_id),
)]
pub async fn delete_webhook(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
    Path(webhook_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state
        .services()
        .webhook_service()
        .delete_webhook(webhook_id, account_id)
        .await?;

    Ok(ApiResponse::<()>::new("Webhook deleted successfully", None))
}

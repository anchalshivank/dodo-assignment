use crate::controller::response::ApiResponse;
use crate::error::AppError;
use crate::models::auth::{
    LoginRequest, LoginResponse, SignupRequest, SignupResponse,
};
use crate::models::{ErrorResponse, RequestContext};
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use tracing_attributes::instrument;
use uuid::Uuid;

/// Sign up a new account
///
/// Creates a new business account with email and password.
/// Returns an API key that should be stored securely.
#[utoipa::path(
post,
path = "/api/v1/auth/signup",
request_body= SignupRequest,
responses(
        (status = 201, description = "Account created successfully", body = SignupResponse),
        (status = 400, description = "Validation error", body = ErrorResponse),
        (status = 409, description = "Email already exists", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "Authentication"
)]
pub async fn signup(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<SignupRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state.services().auth_service().signup(payload, ctx).await?;
    Ok(ApiResponse::new("Business Signed up", Some(response)).with_status(StatusCode::CREATED))
}

/// Login to existing account
///
/// Authenticates with email and password, returns a JWT token.
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 400, description = "Validation error", body = ErrorResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "Authentication"
)]
#[instrument(
    skip(state),
    fields(request = ?request),
)]
pub async fn login(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Json(request): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = state.services().auth_service().login(request,ctx).await?;
    Ok(ApiResponse::new("login", Some(response)))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/generate_api_key",
    responses(
        (status = 200, description = "API key generated", body = String),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    ),
    security(("bearer_auth" = [])),
    tag = "Authentication"
)]
#[instrument(
    skip(state),
    fields(account_id = %account_id),
)]

pub async fn generate_api_key(
    State(state): State<AppState>,
    Extension(account_id): Extension<Uuid>,
    Extension(ctx): Extension<RequestContext>,
) -> Result<impl IntoResponse, AppError> {
    let response = state
        .services()
        .auth_service()
        .generate_api_key(account_id,ctx)
        .await?;
    Ok(ApiResponse::new("api_key", Some(response)))
}

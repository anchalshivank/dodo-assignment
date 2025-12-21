use crate::error::AppError;
use crate::utils::jwt::verify_token;
use axum::{extract::Request, http::HeaderMap, middleware::Next, response::Response};
use uuid::Uuid;

/// Middleware to verify JWT token from Authorization header
pub async fn require_jwt(
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".into()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("Invalid Authorization format".into()))?;

    let claims =
        verify_token(token).map_err(|e| AppError::Unauthorized(format!("Invalid token: {}", e)))?;

    let account_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid account ID in token".into()))?;

    request.extensions_mut().insert(account_id);

    Ok(next.run(request).await)
}

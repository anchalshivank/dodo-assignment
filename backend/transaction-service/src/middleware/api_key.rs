use crate::error::AppError;
use crate::state::AppState;
use crate::utils::api_key::{generate_key_hash, get_account_id};
use axum::extract::State;
use axum::{extract::Request, http::HeaderMap, middleware::Next, response::Response};
use uuid::Uuid;

/// Middleware to verify API key from X-API-Key header
pub async fn require_api_key(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let api_key = request
        .headers()
        .get("X-API-Key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing X-API-Key header".into()))?;
    let account_id =
        get_account_id(api_key).ok_or_else(|| AppError::Unauthorized("Invalid API key".into()))?;
    let key_hash = generate_key_hash(api_key.to_string());
    state
        .services()
        .auth_service()
        .verify_key_hash(account_id, &key_hash)
        .await?;
    request.extensions_mut().insert(account_id);

    Ok(next.run(request).await)
}

/// Middleware that accepts EITHER JWT OR API key
pub async fn require_auth(
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if let Some(auth_header) = headers.get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if let Some(token) = auth_str.strip_prefix("Bearer ") {
                if let Ok(claims) = crate::utils::jwt::verify_token(token) {
                    if let Ok(account_id) = Uuid::parse_str(&claims.sub) {
                        request.extensions_mut().insert(account_id);
                        return Ok(next.run(request).await);
                    }
                }
            }
        }
    }

    if let Some(api_key_header) = headers.get("X-API-Key") {
        if let Ok(api_key) = api_key_header.to_str() {
            if let Some(account_id) = get_account_id(api_key) {
                request.extensions_mut().insert(account_id);
                return Ok(next.run(request).await);
            }
        }
    }

    Err(AppError::Unauthorized(
        "Missing or invalid authentication credentials".into(),
    ))
}

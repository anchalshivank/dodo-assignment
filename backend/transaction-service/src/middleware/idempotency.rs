use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use hmac::digest::Digest;
use sha2::Sha256;
use uuid::Uuid;
use crate::error::AppError;
use crate::models::idempotency::IdempotencyContext;
use crate::state::AppState;

pub async fn idempotency_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let idempotency_key = match request.headers().get("Idempotency-Key") {
        Some(key) => key.to_str().map_err(|_| {
            AppError::Validation("Invalid Idempotency-Key header".to_string())
        })?.to_string(),
        None => {
            return Ok(next.run(request).await);
        }
    };

    let account_id = request
        .extensions()
        .get::<Uuid>()
        .copied()
        .ok_or_else(|| AppError::Unauthorized("Account ID not found".to_string()))?;

    let endpoint = request.uri().path().to_string();

    let (parts, body) = request.into_parts();
    let bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .map_err(|_| AppError::Internal("Failed to read request body".to_string()))?;

    let body_hash = hash_body(&bytes);

    let existing = state.services().idempotency_service().find_by_account_id_and_idempotency_key(account_id, idempotency_key.clone()).await;


    if let Ok(record) = existing {
        if record.endpoint != endpoint || record.request_body_hash != body_hash {
            return Err(AppError::Conflict(
                "Idempotency key reused with different request".to_string(),
            ));
        }

        let status = StatusCode::from_u16(record.response_status_code as u16)
            .unwrap_or(StatusCode::OK);
        return Ok((status, axum::Json(record.response_body)).into_response());
    }

    let mut request = Request::from_parts(parts, Body::from(bytes));

    request.extensions_mut().insert(IdempotencyContext {
        key: idempotency_key,
        endpoint: endpoint.clone(),
        body_hash: body_hash.clone(),
    });

    Ok(next.run(request).await)
}





fn hash_body(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}
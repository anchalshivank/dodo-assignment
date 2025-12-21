use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn new(message: &str, data: Option<T>) -> Self {
        ApiResponse {
            message: message.to_string(),
            data,
        }
    }

    pub fn with_status(self, status: StatusCode) -> impl IntoResponse {
        (status, Json(self))
    }
    pub fn error(message: &str) -> Self {
        Self {
            message: message.to_string(),
            data: None::<T>,
        }
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

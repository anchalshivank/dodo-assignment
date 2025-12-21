use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub mod account;
pub mod auth;
pub mod transaction;
pub mod webhook;
pub mod idempotency;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    #[schema(example = "Validation failed")]
    pub error: String,

    #[schema(example = "Email is already registered")]
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CorrelationId(pub String);

impl From<String> for CorrelationId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TraceId(pub String);

impl From<String> for TraceId {
    fn from(s: String) -> Self {
        TraceId(s)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RequestContext {
    pub trace_id: String,
    pub correlation_id: String,
}

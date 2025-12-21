use serde::{Deserialize, Serialize};
use sqlx::types::JsonValue;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct Endpoint {
    pub id: Uuid,
    pub url: String,
    pub secret: String,
}

pub struct PendingWebhooks {
    pub id: Uuid,
    pub webhook_endpoint_id: Uuid,
    pub payload: JsonValue,
    pub url: String,
    pub secret: String,
    pub correlation_id: Option<String>,
    pub trace_id: Option<String>
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterWebhookRequest {
    pub url: String,
    #[schema(example = "your_secret_key_here")]
    pub secret: String,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct WebhookResponse {
    pub id: Uuid,
    pub account_id: Uuid,
    pub url: String,
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct WebhookListResponse {
    pub webhooks: Vec<WebhookResponse>,
}

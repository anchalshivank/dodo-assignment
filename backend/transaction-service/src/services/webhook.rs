use crate::error::AppError;
use crate::models::transaction::TransactionSerializable;
use crate::models::webhook::{RegisterWebhookRequest, WebhookListResponse, WebhookResponse};
use crate::repositories::webhook::WebhookRepository;
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tracing::info;
use tracing_attributes::instrument;
use uuid::Uuid;
use crate::models::RequestContext;

pub struct WebhookService {
    http_client: Client,
    repository: Arc<WebhookRepository>,
}

impl WebhookService {
    pub fn new(repository: Arc<WebhookRepository>) -> Self {
        Self {
            http_client: Client::new(),
            repository,
        }
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id, request = ?request),
    )]
    pub async fn register(
        &self,
        account_id: Uuid,
        request: RegisterWebhookRequest,
        ctx: RequestContext,
    ) -> Result<WebhookResponse, AppError> {
        if !request.url.starts_with("http://") && !request.url.starts_with("https://") {
            return Err(AppError::Validation("Invalid URL format".into()));
        }

        self.repository
            .register_webhook(account_id, request.url, request.secret, ctx)
            .await
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id),
    )]
    pub async fn get_webhooks(&self, account_id: Uuid) -> Result<WebhookListResponse, AppError> {
        let webhooks = self.repository.get_webhooks(account_id).await?;
        Ok(WebhookListResponse { webhooks })
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id, webhook_id = %webhook_id),
    )]
    pub async fn delete_webhook(&self, webhook_id: Uuid, account_id: Uuid) -> Result<(), AppError> {
        self.repository.delete_webhook(webhook_id, account_id).await
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id, transaction_id = %transaction_id),
    )]
    pub async fn queue_webhook(
        &self,
        transaction_id: Uuid,
        account_id: Uuid,

        ctx: RequestContext
    ) -> Result<(), AppError> {
        let endpoints = self.repository.get_active_endpoints(account_id).await?;
        info!("Endpoints are {:?}", endpoints);
        if endpoints.is_empty() {
            return Ok(());
        }

        let transaction = self.repository.get_transaction(transaction_id).await?;
        let transaction_json: TransactionSerializable = transaction.into();

        let payload = json!({
            "event": "transaction.created",
            "transaction": transaction_json,
        });

        for endpoint in endpoints {
            self.repository
                .queue_delivery(endpoint.id, transaction_id, payload.clone(),ctx.clone())
                .await?;
        }

        Ok(())
    }

    /// Send webhook (called by background worker)
    #[instrument(
            skip(self),
            fields(delivery_id = %delivery_id, url = %url, secret = %secret, payload= ?payload),
        )]
    pub async fn send_webhook(
        &self,
        delivery_id: Uuid,
        url: &str,
        secret: &str,
        payload: serde_json::Value,
        ctx: RequestContext
    ) -> Result<(), AppError> {
        let signature = self.generate_signature(&payload, secret)?;

        let response = self
            .http_client
            .post(url)
            .header("X-Webhook-Signature", signature)
            .header("Content-Type", "application/json")
            .json(&payload)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await;

        match response {
            Ok(resp) if resp.status().is_success() => {
                self.repository.mark_delivered(delivery_id, &resp,ctx).await?;
                Ok(())
            }
            Ok(resp) => {
                let next_retry = self.calculate_next_retry(1);
                self.repository.mark_failed(delivery_id, next_retry, ctx).await?;
                Err(AppError::Internal(format!(
                    "Webhook failed with status: {}",
                    resp.status()
                )))
            }
            Err(e) => {
                let next_retry = self.calculate_next_retry(1);
                self.repository.mark_failed(delivery_id, next_retry, ctx).await?;
                Err(AppError::Internal(format!("Webhook request failed: {}", e)))
            }
        }
    }
    #[instrument(
        skip(self),
        fields(secret = %secret, payload= ?payload),
    )]
    fn generate_signature(
        &self,
        payload: &serde_json::Value,
        secret: &str,
    ) -> Result<String, AppError> {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;

        type HmacSha256 = Hmac<Sha256>;

        let payload_str =
            serde_json::to_string(payload).map_err(|e| AppError::Internal(e.to_string()))?;

        let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
            .map_err(|e| AppError::Internal(e.to_string()))?;

        mac.update(payload_str.as_bytes());

        Ok(format!(
            "sha256={}",
            hex::encode(mac.finalize().into_bytes())
        ))
    }
    #[instrument(
        skip(self),
        fields(attempts= %attempts),
    )]
    fn calculate_next_retry(&self, attempts: i32) -> chrono::NaiveDateTime {
        use chrono::{Duration, Utc};

        let delay_minutes = match attempts {
            1 => 1,
            2 => 5,
            3 => 15,
            4 => 60,
            _ => 360,
        };

        (Utc::now() + Duration::minutes(delay_minutes)).naive_utc()
    }
}

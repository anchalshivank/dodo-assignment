use crate::error::AppError;
use crate::models::webhook::PendingWebhooks;
use crate::services::webhook::WebhookService;
use sqlx::PgPool;
use sqlx::__rt::sleep;
use std::sync::Arc;
use std::time::Duration;
use tracing::error;
use crate::models::RequestContext;

pub struct WebhookWorker {
    db: PgPool,
    webhook_service: Arc<WebhookService>,
}

impl WebhookWorker {
    pub fn new(db: PgPool, webhook_service: Arc<WebhookService>) -> Self {
        Self {
            db,
            webhook_service,
        }
    }

    pub async fn start(self) {
        loop {
            if let Err(e) = self.process_pending_webhooks().await {
                error!("Webhook worker error: {:?}", e);
            }

            sleep(Duration::from_secs(30)).await;
        }
    }

    pub async fn process_pending_webhooks(&self) -> Result<(), AppError> {
        let deliveries = sqlx::query_as!(
            PendingWebhooks,
            r#"
                SELECT wd.id, wd.webhook_endpoint_id, wd.payload, we.url, we.secret, wd.correlation_id, wd.trace_id
                FROM webhook_deliveries wd
                JOIN webhook_endpoints we ON wd.webhook_endpoint_id = we.id
                WHERE wd.status = 'PENDING'
                    AND wd.next_retry_at <= NOW()
                    AND wd.attempts < 5
                LIMIT 100
            "#
        )
        .fetch_all(&self.db)
        .await?;

        for delivery in deliveries {
            let service = self.webhook_service.clone();
            let ctx = RequestContext {
                trace_id: delivery.trace_id.unwrap_or("Unknown".to_string()),
                correlation_id: delivery.correlation_id.unwrap_or("Unknown".to_string()),
            };

            tokio::spawn(async move {
                let _ = service
                    .send_webhook(
                        delivery.id,
                        &delivery.url,
                        &delivery.secret,
                        delivery.payload,
                        ctx
                    )
                    .await;
            });
        }
        Ok(())
    }
}

use crate::error::AppError;
use crate::models::transaction::Transaction;
use crate::models::webhook::{Endpoint, WebhookResponse};
use chrono::NaiveDateTime;
use reqwest::Response;
use sqlx::PgPool;
use uuid::Uuid;
use crate::models::RequestContext;

pub struct WebhookRepository {
    db: PgPool,
}

impl WebhookRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Register new webhook endpoint
    pub async fn register_webhook(
        &self,
        account_id: Uuid,
        url: String,
        secret: String,
        ctx: RequestContext
    ) -> Result<WebhookResponse, AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
let trace_id = trace_id.into();
        let id = Uuid::new_v4();

        let webhook = sqlx::query!(
            r#"
                INSERT INTO webhook_endpoints (id, account_id, url, secret, is_active, correlation_id, trace_id)
                VALUES ($1, $2, $3, $4, true, $5, $6)
                RETURNING id, account_id, url, is_active, created_at, correlation_id, trace_id
            "#,
            id,
            account_id,
            url,
            secret,
            correlation_id,
            trace_id
        )
        .fetch_one(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(WebhookResponse {
            id: webhook.id,
            account_id: webhook.account_id,
            url: webhook.url,
            is_active: webhook.is_active,
            created_at: webhook.created_at.to_string(),
        })
    }

    /// Get all webhooks for an account
    pub async fn get_webhooks(&self, account_id: Uuid) -> Result<Vec<WebhookResponse>, AppError> {
        let webhooks = sqlx::query!(
            r#"
                SELECT id, account_id, url, is_active, created_at
                FROM webhook_endpoints
                WHERE account_id = $1
                ORDER BY created_at DESC
            "#,
            account_id
        )
        .fetch_all(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(webhooks
            .into_iter()
            .map(|w| WebhookResponse {
                id: w.id,
                account_id: w.account_id,
                url: w.url,
                is_active: w.is_active,
                created_at: w.created_at.to_string(),
            })
            .collect())
    }

    /// Delete webhook
    pub async fn delete_webhook(&self, webhook_id: Uuid, account_id: Uuid) -> Result<(), AppError> {

        let result = sqlx::query!(
            r#"
                DELETE FROM webhook_endpoints
                WHERE id = $1 AND account_id = $2
            "#,
            webhook_id,
            account_id
        )
        .execute(&self.db)
        .await
        .map_err(AppError::from)?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("Webhook not found".into()));
        }

        Ok(())
    }

    /// Get active endpoints for account
    pub async fn get_active_endpoints(&self, account_id: Uuid) -> Result<Vec<Endpoint>, AppError> {
        let endpoints = sqlx::query_as!(
            Endpoint,
            r#"
                SELECT id, url, secret
                FROM webhook_endpoints
                WHERE account_id = $1 AND is_active = true
            "#,
            account_id
        )
        .fetch_all(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(endpoints)
    }

    pub async fn queue_delivery(
        &self,
        webhook_endpoint_id: Uuid,
        transaction_id: Uuid,
        payload: serde_json::Value,
        ctx: RequestContext
    ) -> Result<(), AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
let trace_id = trace_id.into();
        let delivery_id = Uuid::new_v4();

        sqlx::query!(
            r#"
                INSERT INTO webhook_deliveries
                (id, webhook_endpoint_id, transaction_id, payload, status, next_retry_at, correlation_id, trace_id)
                VALUES ($1, $2, $3, $4, 'PENDING', NOW(), $5, $6)
            "#,
            delivery_id,
            webhook_endpoint_id,
            transaction_id,
            payload,
            correlation_id,
            trace_id
        )
        .execute(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    /// Update delivery status to DELIVERED
    pub async fn mark_delivered(
        &self,
        delivery_id: Uuid,
        response: &Response,
        ctx: RequestContext
    ) -> Result<(), AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
let trace_id = trace_id.into();
        sqlx::query!(
            r#"
                UPDATE webhook_deliveries
                SET status = 'DELIVERED',
                    last_attempt_at = NOW(),
                    response_status_code = $1,
                    attempts = attempts + 1,
                    correlation_id = $2,
                    trace_id = $3
                WHERE id = $4
            "#,
            response.status().as_u16() as i32,
            correlation_id,
            trace_id,
            delivery_id
        )
        .execute(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    /// Update delivery status to FAILED with retry
    pub async fn mark_failed(
        &self,
        delivery_id: Uuid,
        next_retry: NaiveDateTime,
        ctx: RequestContext
    ) -> Result<(), AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
        sqlx::query!(
            r#"
                UPDATE webhook_deliveries
                SET status = 'FAILED',
                    last_attempt_at = NOW(),
                    next_retry_at = $1,
                    attempts = attempts + 1,
                    correlation_id = $2,
                    trace_id = $3
                WHERE id = $4
            "#,
            next_retry,
            correlation_id,
            trace_id,
            delivery_id
        )
        .execute(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    pub async fn get_transaction(&self, transaction_id: Uuid) -> Result<Transaction, AppError> {
        let transaction = sqlx::query_as!(
            Transaction,
            r#"
                SELECT id, from_account_id, to_account_id, amount, transaction_type, description, created_at, correlation_id, trace_id
                FROM transactions
                WHERE id = $1
            "#,
            transaction_id
        )
            .fetch_one(&self.db)
            .await
            .map_err(AppError::from)?;

        Ok(transaction)
    }
}

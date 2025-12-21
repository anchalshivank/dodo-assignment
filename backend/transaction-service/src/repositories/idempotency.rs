use sqlx::PgPool;
use uuid::Uuid;
use crate::error::AppError;
use crate::models::idempotency::{IdempotencyContext, IdempotencyRecord};

pub struct IdempotencyRepository{

    db: PgPool

}

impl IdempotencyRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn find_by_account_id_and_idempotency_key(&self, account_id: Uuid, idempotency_key: String) -> Result<IdempotencyRecord, AppError> {
        let existing = sqlx::query_as!(
        IdempotencyRecord,
        r#"
        SELECT
            idempotency_key,
            account_id,
            endpoint,
            request_body_hash,
            transaction_id,
            response_status_code,
            response_body
        FROM idempotency_keys
        WHERE idempotency_key = $1
          AND account_id = $2
          AND expires_at > NOW()
        "#,
        idempotency_key,
        account_id
    )
            .fetch_optional(&self.db)
            .await
            .map_err(AppError::from)?;
        existing.ok_or_else(|| AppError::NotFound("idempotency_key".to_string()))
    }

    pub async fn save_idempotent_response(
        &self,
        account_id: Uuid,
        context: &IdempotencyContext,
        transaction_id: Option<Uuid>,
        status_code: u16,
        response_body: serde_json::Value,
    ) -> Result<(), AppError> {
        sqlx::query!(
        r#"
        INSERT INTO idempotency_keys
            (idempotency_key, account_id, endpoint, request_body_hash,
             transaction_id, response_status_code, response_body)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (idempotency_key) DO NOTHING
        "#,
        context.key,
        account_id,
        context.endpoint,
        context.body_hash,
        transaction_id,
        status_code as i32,
        response_body
    )
            .execute(&self.db)
            .await
            .map_err(AppError::from)?;

        Ok(())
    }

}
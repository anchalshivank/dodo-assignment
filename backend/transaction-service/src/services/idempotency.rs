use std::sync::Arc;
use uuid::Uuid;
use crate::error::AppError;
use crate::models::idempotency::{IdempotencyContext, IdempotencyRecord};
use crate::repositories::idempotency::IdempotencyRepository;

pub struct IdempotencyService {
    repository: Arc<IdempotencyRepository>
}

impl IdempotencyService {
    pub fn new(repository: Arc<IdempotencyRepository>) -> Self {
        Self { repository }
    }
    pub async fn find_by_account_id_and_idempotency_key(&self, account_id: Uuid, idempotency_key: String) -> Result<IdempotencyRecord, AppError> {
        self.repository.find_by_account_id_and_idempotency_key(account_id, idempotency_key).await
        //we can update the cache here!
    }

    pub async fn save_idempotent_response(
        &self,
        account_id: Uuid,
        context: &IdempotencyContext,
        transaction_id: Option<Uuid>,
        status_code: u16,
        response_body: serde_json::Value,
    ) -> Result<(), AppError> {
        self.repository.save_idempotent_response(account_id, context, transaction_id, status_code, response_body).await
    }
}
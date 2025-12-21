use crate::repositories::account::AccountRepository;
use crate::repositories::auth::AuthRepository;
use crate::repositories::idempotency::IdempotencyRepository;
use crate::repositories::transaction::TransactionRepository;
use crate::repositories::webhook::WebhookRepository;
use crate::services::Services;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    services: Services,
}

impl AppState {
    pub fn builder() -> AppStateBuilder {
        AppStateBuilder::default()
    }
    pub fn services(&self) -> &Services {
        &self.services
    }
}

#[derive(Default)]
pub struct AppStateBuilder {
    db: Option<PgPool>,
}

impl AppStateBuilder {
    pub fn db(mut self, db: PgPool) -> Self {
        self.db = Some(db);
        self
    }
    pub fn build(self) -> AppState {
        let db = self.db.expect("Database pool is required");

        let auth_repo = Arc::new(AuthRepository::new(db.clone()));
        let transaction_repo = Arc::new(TransactionRepository::new(db.clone()));
        let account_repo = Arc::new(AccountRepository::new(db.clone()));
        let webhook_repo = Arc::new(WebhookRepository::new(db.clone()));
        let idempotency_repo = Arc::new(IdempotencyRepository::new(db.clone()));
        let services = Services::new(auth_repo, transaction_repo, account_repo, webhook_repo, idempotency_repo);

        AppState { services }
    }
}

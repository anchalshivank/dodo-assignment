use crate::repositories::account::AccountRepository;
use crate::repositories::auth::AuthRepository;
use crate::repositories::transaction::TransactionRepository;
use crate::repositories::webhook::WebhookRepository;
use crate::services::account::AccountService;
use crate::services::auth::AuthService;
use crate::services::transaction::TransactionService;
use crate::services::webhook::WebhookService;
use std::sync::Arc;
use crate::repositories::idempotency::IdempotencyRepository;
use crate::services::idempotency::IdempotencyService;

pub mod account;
pub mod auth;
pub mod transaction;
pub mod webhook;
pub mod idempotency;

#[derive(Clone)]
pub struct Services {
    auth_service: Arc<AuthService>,
    transaction_service: Arc<TransactionService>,
    account_service: Arc<AccountService>,
    webhook_service: Arc<WebhookService>,
    idempotency_service: Arc<IdempotencyService>
}

impl Services {
    pub fn new(
        auth_repo: Arc<AuthRepository>,
        transaction_repo: Arc<TransactionRepository>,
        account_repo: Arc<AccountRepository>,
        webhook_repo: Arc<WebhookRepository>,
        idempotency_repo: Arc<IdempotencyRepository>,
    ) -> Self {
        let auth_service = Arc::new(AuthService::new(auth_repo));
        let webhook_service = Arc::new(WebhookService::new(webhook_repo));
        let account_service = Arc::new(AccountService::new(account_repo));
        let transaction_service = Arc::new(TransactionService::new(
            transaction_repo,
            webhook_service.clone(),
        ));
        let idempotency_service = Arc::new(IdempotencyService::new(idempotency_repo));

        Self {
            auth_service,
            transaction_service,
            account_service,
            webhook_service,
            idempotency_service
        }
    }

    pub fn auth_service(&self) -> Arc<AuthService> {
        self.auth_service.clone()
    }

    pub fn transaction_service(&self) -> Arc<TransactionService> {
        self.transaction_service.clone()
    }

    pub fn account_service(&self) -> Arc<AccountService> {
        self.account_service.clone()
    }

    pub fn webhook_service(&self) -> Arc<WebhookService> {
        self.webhook_service.clone()
    }
    
    pub fn idempotency_service(&self) -> Arc<IdempotencyService> {
        self.idempotency_service.clone()
    }
}

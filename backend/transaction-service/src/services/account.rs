use crate::error::AppError;
use crate::models::account::Balance;
use crate::models::auth::AccountApiResponse;
use crate::repositories::account::AccountRepository;
use std::sync::Arc;
use tracing_attributes::instrument;
use uuid::Uuid;

pub struct AccountService {
    repository: Arc<AccountRepository>,
}

impl AccountService {
    pub fn new(repository: Arc<AccountRepository>) -> Self {
        Self { repository }
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id),
    )]
    pub async fn get_balance(&self, account_id: Uuid) -> Result<Balance, AppError> {
        let balance = self.repository.get_balance(account_id).await?;
        Ok(Balance::new(balance))
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id),
    )]
    pub async fn get_account(&self, account_id: Uuid) -> Result<AccountApiResponse, AppError> {
        let account = self.repository.get_account(account_id).await?.into();
        Ok(account)
    }
    #[instrument(skip(self))]
    pub async fn get_all_accounts(&self) -> Result<Vec<AccountApiResponse>, AppError> {
        let accounts = self
            .repository
            .get_all_accounts()
            .await?
            .into_iter()
            .map(|account| account.into())
            .collect();
        Ok(accounts)
    }
}

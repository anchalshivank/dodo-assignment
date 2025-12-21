use crate::error::AppError;
use crate::models::auth::Account;
use rust_decimal::prelude::ToPrimitive;
use sqlx::PgPool;
use tracing_attributes::instrument;
use uuid::Uuid;

pub struct AccountRepository {
    db: PgPool,
}

impl AccountRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id),
    )]
    pub async fn get_balance(&self, account_id: Uuid) -> Result<f32, AppError> {
        let balance = sqlx::query_scalar!("SELECT balance FROM accounts WHERE id = $1", account_id)
            .fetch_one(&self.db)
            .await
            .map_err(AppError::from)?;
        let balance = balance
            .to_f32()
            .ok_or_else(|| AppError::Internal("Failed to convert balance to f32".to_string()))?;

        Ok(balance)
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id),
    )]
    pub async fn get_account(&self, account_id: Uuid) -> Result<Account, AppError> {
        let account = sqlx::query_as!(
            Account,
            r#"
                SELECT * FROM accounts where id = $1"#,
            account_id
        )
        .fetch_one(&self.db)
        .await
        .map_err(AppError::from)?;
        Ok(account)
    }

    #[instrument(skip(self))]
    pub async fn get_all_accounts(&self) -> Result<Vec<Account>, AppError> {
        let accounts = sqlx::query_as!(
            Account,
            r#"
                SELECT * FROM accounts"#
        )
        .fetch_all(&self.db)
        .await
        .map_err(AppError::from)?;
        Ok(accounts)
    }
}

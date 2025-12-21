use crate::error::AppError;
use crate::models::account::{CreateAccountParams, CreateApiKeyParams};
use crate::models::auth::Account;
use sqlx::PgPool;
use tracing_attributes::instrument;
use uuid::Uuid;
use crate::models::RequestContext;

pub struct AuthRepository {
    db: PgPool,
}

impl AuthRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Create account and API key in a single transaction (atomic operation)
    #[instrument(
            skip(self),
            fields(account_params = ?account_params, api_key_params = ?api_key_params),
        )]
    pub async fn create_account_with_api_key(
        &self,
        account_params: CreateAccountParams,
        api_key_params: CreateApiKeyParams,
        ctx: RequestContext,
    ) -> Result<Account, AppError> {
let RequestContext {correlation_id, trace_id} = ctx;

        let mut tx = self.db.begin().await.map_err(AppError::from)?;

        let account = sqlx::query_as!(
            Account,
            r#"
            INSERT INTO accounts (id, business_name, email, phone_number, password_hash, balance, correlation_id, trace_id)
            VALUES ($1, $2, $3, $4, $5, 0.00, $6, $7)
            RETURNING id, business_name, email, phone_number, password_hash, balance, created_at, updated_at, correlation_id, trace_id
            "#,
            account_params.id,
            account_params.business_name,
            account_params.email,
            account_params.phone_number,
            account_params.password_hash,
            correlation_id,
            trace_id
        )
            .fetch_one(&mut *tx)
            .await
            .map_err(AppError::from)?;

        sqlx::query!(
            r#"
            INSERT INTO api_keys (id, account_id, key_hash, key_prefix, is_active, correlation_id, trace_id)
            VALUES ($1, $2, $3, $4, true, $5, $6)
            "#,
            api_key_params.id,
            api_key_params.account_id,
            api_key_params.key_hash,
            api_key_params.key_prefix,
            correlation_id,
            trace_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::from)?;

        tx.commit().await.map_err(AppError::from)?;

        Ok(account)
    }

    #[instrument(
        skip(self),
        fields(email = %email),
    )]
    pub async fn find_by_email(&self, email: &str) -> Result<Option<Account>, AppError> {
        sqlx::query_as!(Account, "SELECT * FROM accounts WHERE email = $1", email)
            .fetch_optional(&self.db)
            .await
            .map_err(AppError::from)
    }
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Account>, AppError> {
        sqlx::query_as!(Account, "SELECT * FROM accounts WHERE id = $1", id)
            .fetch_optional(&self.db)
            .await
            .map_err(AppError::from)
    }

    /// Verify API key by checking hash in database
    #[instrument(
                skip(self),
                fields(account_id = %account_id),
            )]
    pub async fn get_key_hash(&self, account_id: Uuid) -> Result<Option<String>, AppError> {
        let result = sqlx::query!(
            r#"
            SELECT key_hash
            FROM api_keys
            WHERE account_id = $1 AND is_active = true
            "#,
            account_id
        )
        .fetch_optional(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(result.map(|record| record.key_hash))
    }

    /// Update Api Key
    #[instrument(
                skip(self),
                fields(api_key_params = ?api_key_params),
            )]
    pub async fn update_api_key(&self, api_key_params: CreateApiKeyParams, ctx: RequestContext) -> Result<(), AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
let trace_id = trace_id.into();
        sqlx::query!(
            r#"
        UPDATE api_keys
        SET key_hash = $1, key_prefix = $2, correlation_id = $3, trace_id = $4
        WHERE account_id = $5 AND is_active = true
        "#,
            api_key_params.key_hash,
            api_key_params.key_prefix,
            correlation_id,
            trace_id,
            api_key_params.account_id
        )
        .execute(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }
}

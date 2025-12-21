use crate::error::AppError;
use crate::models::transaction::{
    AccountUpdate, CreditRequest, CreditResponse, DebitRequest, DebitResponse, Transaction,
    TransferRequest, TransferResponse,
};
use rust_decimal::Decimal;
use sqlx::PgPool;
use tracing_attributes::instrument;
use uuid::Uuid;
use crate::models::RequestContext;

pub struct TransactionRepository {
    db: PgPool,
}

impl TransactionRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    #[instrument(
        skip(self),
        fields(request = ?request)
    )]
    pub async fn credit(&self, request: CreditRequest, ctx: RequestContext) -> Result<CreditResponse, AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
let trace_id = trace_id.into();
        let CreditRequest {
            amount,
            to_account_id,
        } = request;

        let amount = Decimal::from_f32_retain(amount)
            .ok_or_else(|| AppError::Validation("Invalid amount".to_string()))?;

        let mut tx = self.db.begin().await.map_err(AppError::from)?;

        let response = sqlx::query_as!(
            AccountUpdate,
            r#"
                UPDATE accounts
                SET balance = balance + $1, correlation_id = $2, trace_id = $3
                WHERE id = $4
                RETURNING id, balance, correlation_id, trace_id
            "#,
            amount,
            correlation_id,
            trace_id,
            to_account_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::from)?;

        let transaction_id = Uuid::new_v4();
        sqlx::query!(
            r#"
                INSERT INTO transactions (id, from_account_id, to_account_id, amount, transaction_type, description, correlation_id, trace_id)
                VALUES ($1, NULL, $2, $3, 'CREDIT', $4, $5, $6)
            "#,
            transaction_id,
            to_account_id,
            amount,
            format!("Credit to account {}", to_account_id),
            correlation_id,
            trace_id,
        )
            .execute(&mut *tx)
            .await
            .map_err(AppError::from)?;

        tx.commit().await.map_err(AppError::from)?;

        Ok((transaction_id, response).into())
    }

    #[instrument(
        skip(self),
        fields(request = ?request)
    )]
    pub async fn debit(&self, request: DebitRequest, ctx: RequestContext) -> Result<DebitResponse, AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
let trace_id = trace_id.into();

        let DebitRequest {
            amount,
            from_account_id,
        } = request;

        let amount = Decimal::from_f32_retain(amount)
            .ok_or_else(|| AppError::Validation("Invalid amount".to_string()))?;

        let mut tx = self.db.begin().await.map_err(AppError::from)?;

        let response = sqlx::query_as!(
            AccountUpdate,
            r#"
                UPDATE accounts
                SET balance = balance - $1, correlation_id = $2, trace_id = $3
                WHERE id = $4
                RETURNING id, balance, correlation_id, trace_id
            "#,
            amount,
            correlation_id,
            trace_id,
            from_account_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::Conflict("Insufficient balance".to_string()))?;
        let transaction_id = Uuid::new_v4();
        sqlx::query!(
            r#"
                INSERT INTO transactions (id, from_account_id, to_account_id, amount, transaction_type, description, correlation_id, trace_id)
                VALUES ($1, $2, NULL, $3, 'DEBIT', $4, $5, $6)
            "#,
            transaction_id,
            from_account_id,
            amount,
            format!("Debit from account {}", from_account_id),
            correlation_id,
            trace_id,
        )
            .execute(&mut *tx)
            .await
            .map_err(AppError::from)?;

        tx.commit().await.map_err(AppError::from)?;

        Ok((transaction_id, response).into())
    }

    #[instrument(
        skip(self),
        fields(request = ?request)
    )]
    pub async fn transfer(&self, request: TransferRequest,ctx: RequestContext) -> Result<TransferResponse, AppError> {
let RequestContext {correlation_id, trace_id} = ctx;
let correlation_id = correlation_id.into();
        let TransferRequest {
            amount,
            from_account_id,
            to_account_id,
        } = request;

        let amount = Decimal::from_f32_retain(amount)
            .ok_or_else(|| AppError::Validation("Invalid amount".to_string()))?;

        let mut tx = self.db.begin().await.map_err(AppError::from)?;

        let from_response = sqlx::query_as!(
            AccountUpdate,
            r#"
                UPDATE accounts
                SET balance = balance - $1, correlation_id = $2, trace_id = $3
                WHERE id = $4
                RETURNING id, balance, correlation_id, trace_id
            "#,
            amount,
            correlation_id,
            trace_id,
            from_account_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::Conflict("Insufficient balance".to_string()))?;

        let to_response = sqlx::query_as!(
            AccountUpdate,
            r#"
                UPDATE accounts
                SET balance = balance + $1, correlation_id = $2, trace_id = $3
                WHERE id = $4
                RETURNING id, balance, correlation_id, trace_id
            "#,
            amount,
            correlation_id,
            trace_id,
            from_account_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::from)?;

        let transaction_id = Uuid::new_v4();
        sqlx::query!(
            r#"
                INSERT INTO transactions (id, from_account_id, to_account_id, amount, transaction_type, description, correlation_id, trace_id)
                VALUES ($1, $2, $3, $4, 'TRANSFER', $5, $6,$7)
            "#,
            transaction_id,
            from_account_id,
            to_account_id,
            amount,
            format!("Transfer from {} to {}", from_account_id, to_account_id),
            correlation_id,
            trace_id,
        )
            .execute(&mut *tx)
            .await
            .map_err(AppError::from)?;

        tx.commit().await.map_err(AppError::from)?;

        Ok(TransferResponse {
            transaction_id,
            from_account_id,
            to_account_id,
            from_balance: from_response.balance,
            to_balance: to_response.balance,
        })
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id)
    )]
    pub async fn history(&self, account_id: Uuid) -> Result<Vec<Transaction>, AppError> {
        let transactions = sqlx::query_as!(
            Transaction,
            "SELECT * FROM transactions WHERE id = $1",
            account_id
        )
        .fetch_all(&self.db)
        .await
        .map_err(AppError::from)?;

        Ok(transactions)
    }
}

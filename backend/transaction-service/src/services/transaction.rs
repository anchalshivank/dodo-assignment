use crate::error::AppError;
use crate::models::transaction::TransactionContext;
use crate::models::transaction::*;
use crate::repositories::transaction::TransactionRepository;
use crate::services::webhook::WebhookService;
use std::sync::Arc;
use tracing::info;
use tracing_attributes::instrument;
use uuid::Uuid;
use crate::models::RequestContext;

pub struct TransactionService {
    repository: Arc<TransactionRepository>,
    webhook_service: Arc<WebhookService>,
}

impl TransactionService {
    pub fn new(
        repository: Arc<TransactionRepository>,
        webhook_service: Arc<WebhookService>,
    ) -> Self {
        Self {
            repository,
            webhook_service,
        }
    }

    #[instrument(
        skip(self),
        fields(request = ?request, context = ?context)
    )]
    pub async fn credit(
        &self,
        context: TransactionContext,
        request: CreditRequest,

        ctx: RequestContext
    ) -> Result<CreditApiResponse, AppError> {
        self.authorize_credit(&context, &request)?;
        let response = self.repository.credit(request,ctx.clone()).await?;
        let webhook_service = self.webhook_service.clone();
        let transaction_id = response.transaction_id;
        let account_id = response.id;

        tokio::spawn(async move {
            info!("credit started! ");
            if let Err(e) = webhook_service
                .queue_webhook(transaction_id, account_id,ctx)
                .await
            {
                tracing::error!("Failed to queue webhook: {}", e);
            }

            info!("credit done! ");
        });
        Ok(response.into())
    }

    #[instrument(
        skip(self),
        fields(request = ?request, context = ?context)
    )]
    pub async fn debit(
        &self,
        context: TransactionContext,
        request: DebitRequest,

        ctx: RequestContext
    ) -> Result<DebitApiResponse, AppError> {
        self.authorize_debit(&context, &request)?;
        let response = self.repository.debit(request,ctx.clone()).await?;
        let webhook_service = self.webhook_service.clone();
        let transaction_id = response.transaction_id;
        let account_id = response.id;
        tokio::spawn(async move {
            if let Err(e) = webhook_service
                .queue_webhook(transaction_id, account_id,ctx)
                .await
            {
                tracing::error!("Failed to queue webhook: {}", e);
            }
        });
        Ok(response.into())
    }

    #[instrument(
        skip(self),
        fields(request = ?request, context = ?context)
    )]
    pub async fn transfer(
        &self,
        context: TransactionContext,
        request: TransferRequest,

        ctx: RequestContext
    ) -> Result<TransferApiResponse, AppError> {
        self.authorize_transfer(&context, &request)?;
        let response = self.repository.transfer(request,ctx.clone()).await?;
        let webhook_service = self.webhook_service.clone();
        let transaction_id = response.transaction_id;
        let from_id = response.from_account_id;
        let to_id = response.to_account_id;

        tokio::spawn(async move {
            let task_a = webhook_service.queue_webhook(transaction_id, from_id,ctx.clone());
            let task_b = webhook_service.queue_webhook(transaction_id, to_id,ctx);

            if let (Err(e1), Err(e2)) = tokio::join!(task_a, task_b) {
                tracing::error!("Webhook queueing failed: {} | {}", e1, e2);
            }
        });
        Ok(response.into())
    }
    #[instrument(
        skip(self),
        fields(account_id = %account_id)
    )]
    pub async fn history(
        &self,
        account_id: Uuid,
    ) -> Result<Vec<TransactionSerializable>, AppError> {
        let transactions = self.repository.history(account_id).await?;
        Ok(transactions
            .into_iter()
            .map(TransactionSerializable::from)
            .collect())
    }

    fn authorize_credit(
        &self,
        context: &TransactionContext,
        request: &CreditRequest,
    ) -> Result<(), AppError> {
        match context {
            TransactionContext::Admin => Ok(()),
            TransactionContext::User(user_id) => {
                if request.to_account_id == *user_id {
                    Ok(())
                } else {
                    Err(AppError::Unauthorized("Can only credit own account".into()))
                }
            }
        }
    }

    fn authorize_debit(
        &self,
        context: &TransactionContext,
        request: &DebitRequest,
    ) -> Result<(), AppError> {
        match context {
            TransactionContext::Admin => Ok(()),
            TransactionContext::User(user_id) => {
                if request.from_account_id == *user_id {
                    Ok(())
                } else {
                    Err(AppError::Unauthorized("Can only debit own account".into()))
                }
            }
        }
    }

    fn authorize_transfer(
        &self,
        context: &TransactionContext,
        request: &TransferRequest,
    ) -> Result<(), AppError> {
        match context {
            TransactionContext::Admin => Ok(()),
            TransactionContext::User(user_id) => {
                if request.from_account_id == *user_id {
                    Ok(())
                } else {
                    Err(AppError::Unauthorized(
                        "Can only transfer from own account".into(),
                    ))
                }
            }
        }
    }
}

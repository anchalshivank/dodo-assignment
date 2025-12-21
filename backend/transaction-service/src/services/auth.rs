use crate::error::AppError;
use crate::models::account::{CreateAccountParams, CreateApiKeyParams};
use crate::models::auth::{
    AccountInfo, ApiKey, ApiKeyGeneration, LoginRequest, LoginResponse, SignupRequest,
    SignupResponse,
};
use crate::models::RequestContext;
use crate::repositories::auth::AuthRepository;
use crate::utils::api_key::generate_api_key;
use crate::utils::jwt::create_token;
use crate::utils::password::{hash_password, verify_password};
use std::sync::Arc;
use tracing::info;
use tracing_attributes::instrument;
use uuid::Uuid;
use validator::Validate;

pub struct AuthService {
    repository: Arc<AuthRepository>,
}

impl AuthService {
    pub fn new(repository: Arc<AuthRepository>) -> Self {
        Self { repository }
    }

    #[instrument(
        skip(self),
        fields(request = ?request),
    )]
    pub async fn signup(&self, request: SignupRequest, ctx: RequestContext) -> Result<SignupResponse, AppError> {
        request
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;

        if self
            .repository
            .find_by_email(&request.email)
            .await?
            .is_some()
        {
            return Err(AppError::Conflict("Email already exists".into()));
        }

        let password_hash = hash_password(&request.password)?;

        let account_id = Uuid::new_v4();
        let api_key_id = Uuid::new_v4();

        //api_key to be shown, key hash to be saved and key_prefix for quick lookup
        let ApiKeyGeneration {
            api_key,
            key_hash,
            key_prefix,
        } = generate_api_key(account_id);

        let account = self
            .repository
            .create_account_with_api_key(
                CreateAccountParams {
                    id: account_id,
                    business_name: request.business_name.clone(),
                    email: request.email.clone(),
                    phone_number: Some(request.phone_number.clone()),
                    password_hash,
                },
                CreateApiKeyParams {
                    id: api_key_id,
                    account_id,
                    key_hash,
                    key_prefix,
                }
                ,
                ctx
            )
            .await?;

        let access_token = create_token(account_id)
            .map_err(|e| AppError::Internal(format!("Token creation failed: {}", e)))?;

        Ok(SignupResponse {
            access_token,
            token_type: "bearer".to_string(),
            expires_in: 3600,
            account: account.into(),
            api_key,
        })
    }

    #[instrument(
        skip(self),
        fields(request = ?request),
    )]
    pub async fn login(&self, request: LoginRequest, ctx: RequestContext) -> Result<LoginResponse, AppError> {
        request
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;

        let account = self
            .repository
            .find_by_email(&request.email)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Account does not exists".into()))?;

        let is_valid = verify_password(&request.password, &account.password_hash);

        if !is_valid {
            return Err(AppError::Unauthorized("Invalid credentials".into()));
        }

        let access_token = create_token(account.id)
            .map_err(|e| AppError::Internal(format!("Token creation failed: {}", e)))?;

        Ok(LoginResponse {
            access_token,
            token_type: "bearer".to_string(),
            expires_in: 3600,
            account: AccountInfo {
                id: account.id,
                business_name: account.business_name,
                email: account.email,
                balance: account.balance.to_string(),
            },
        })
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id),
    )]
    pub async fn generate_api_key(&self, account_id: Uuid,  ctx: RequestContext) -> Result<ApiKey, AppError> {
        if self.repository.find_by_id(account_id).await?.is_none() {
            return Err(AppError::Conflict("Account does not exists".into()));
        }
        let ApiKeyGeneration {
            api_key,
            key_hash,
            key_prefix,
        } = generate_api_key(account_id);
        let id = Uuid::new_v4();
        self.repository
            .update_api_key(CreateApiKeyParams {
                id,
                account_id,
                key_hash,
                key_prefix,
            }, ctx)
            .await?;
        Ok(api_key)
    }

    #[instrument(
        skip(self),
        fields(account_id = %account_id, key_hash = %key_hash),

    )]
    pub async fn verify_key_hash(
        &self,
        account_id: Uuid,
        key_hash: &str,
    ) -> Result<bool, AppError> {
        if self.repository.find_by_id(account_id).await?.is_none() {
            return Err(AppError::Conflict("Account does not exists".into()));
        }

        match self.repository.get_key_hash(account_id).await? {
            None => {
                return Err(AppError::Unauthorized("No key hash found".into()));
            }
            Some(db_hash) => {
                info!("request hash {} - db hash {}", key_hash, db_hash);

                if db_hash != key_hash {
                    return Err(AppError::Unauthorized("Key hash doesn't match".into()));
                } else {
                    Ok(true)
                }
            }
        }
    }
}

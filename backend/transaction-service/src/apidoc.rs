use crate::controller;
use crate::models;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        // Auth
        controller::auth::signup,
        controller::auth::login,
        controller::auth::generate_api_key,

        // Account
        controller::account::balance,
        controller::account::account,
        controller::account::accounts,

        // Admin Transactions
        controller::admin_transaction::admin_credit,
        controller::admin_transaction::admin_debit,
        controller::admin_transaction::admin_transfer,

        // User Transactions
        controller::user_transaction::user_credit,
        controller::user_transaction::user_debit,
        controller::user_transaction::user_transfer,
        controller::user_transaction::history,

        // Webhooks
        controller::webhook::register_webhook,
        controller::webhook::get_webhooks,
        controller::webhook::delete_webhook,
    ),
    components(
        schemas(
            // Auth models
            models::auth::SignupRequest,
            models::auth::SignupResponse,
            models::auth::LoginRequest,
            models::auth::LoginResponse,
            models::auth::AccountInfo,
            models::auth::AccountApiResponse,

            // Transaction models
            models::transaction::CreditRequest,
            models::transaction::DebitRequest,
            models::transaction::TransferRequest,
            models::transaction::TransactionSerializable,

            // Webhook models
            models::webhook::RegisterWebhookRequest,
            models::webhook::WebhookResponse,
            models::webhook::WebhookListResponse,

            // Common
            models::ErrorResponse,
        )
    ),
    tags(
        (name = "Authentication", description = "Account authentication"),
        (name = "Accounts", description = "Account management"),
        (name = "Admin Transactions", description = "Admin transaction operations"),
        (name = "User Transactions", description = "User transaction operations"),
        (name = "Webhooks", description = "Webhook management")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
            components.add_security_scheme(
                "api_key",
                utoipa::openapi::security::SecurityScheme::ApiKey(
                    utoipa::openapi::security::ApiKey::Header(
                        utoipa::openapi::security::ApiKeyValue::new("X-API-Key"),
                    ),
                ),
            );
        }
    }
}
use crate::controller::account::{account, accounts, balance};
use crate::controller::admin_transaction::{admin_credit, admin_debit, admin_transfer};
use crate::controller::auth::{generate_api_key, login, signup};
use crate::controller::user_transaction::{history, user_credit, user_debit, user_transfer};
use crate::controller::webhook::{delete_webhook, get_webhooks, register_webhook};
use crate::middleware::api_key::require_api_key;
use crate::middleware::auth::require_jwt;
use crate::middleware::idempotency::idempotency_middleware;
use crate::middleware::observability::observability_middleware;
use crate::middleware::rate_limit::{rate_limit_middleware, RateLimiter};
use crate::state::AppState;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tracing::{info, instrument};

pub fn api_v1_routes(state: AppState, rate_limiter: RateLimiter) -> Router<AppState> {
    let idempotent_routes = Router::new()
        .route("/credit", post(user_credit))
        .route("/debit", post(user_debit))
        .route("/transfer", post(user_transfer))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            idempotency_middleware,
        ));

    let user_transaction_routes = Router::new()
        .merge(idempotent_routes)
        .route("/history", get(history));

    let protected_routes = Router::new()
        .nest("/accounts", account_routes())
        .nest("/admin/transactions", admin_transaction_routes())
        .nest("/user/transactions", user_transaction_routes)
        .nest("/webhooks", webhook_routes())
        .route_layer(axum::middleware::from_fn_with_state(
            rate_limiter.clone(),
            rate_limit_middleware,
        ))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            require_api_key,
        ));

    Router::new()
        .nest("/auth", auth_routes())
        .merge(protected_routes)
        .layer(axum::middleware::from_fn(observability_middleware))
}

fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
        .route(
            "/generate_api_key",
            get(generate_api_key).layer(axum::middleware::from_fn(require_jwt)),
        )
}

fn account_routes() -> Router<AppState> {
    Router::new()
        .route("/balance", get(balance))
        .route("/me", get(account))
        .route("/all", get(accounts))
}

fn admin_transaction_routes() -> Router<AppState> {
    Router::new()
        .route("/credit", post(admin_credit))
        .route("/debit", post(admin_debit))
        .route("/transfer", post(admin_transfer))
}

fn webhook_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(register_webhook).get(get_webhooks))
        .route("/{webhook_id}", delete(delete_webhook))
}

#[instrument]
pub async fn root() -> Json<Value> {
    info!("Root endpoint called");
    Json(json!({
        "service": "transaction-service",
        "status": "running",
        "version": "0.1.0"
    }))
}

#[instrument]
pub async fn health() -> Json<Value> {
    info!("Health check called");
    Json(json!({
        "status": "healthy"
    }))
}
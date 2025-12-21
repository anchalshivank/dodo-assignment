use axum::{routing::get, Router};
use std::net::SocketAddr;
use tracing::{debug, info};
use transaction_service::apidoc::ApiDoc;
use transaction_service::database::get_pool;
use transaction_service::routes::{api_v1_routes, health, root};
use transaction_service::state::AppState;
use transaction_service::tracing::init_simple_tracing;
use transaction_service::utils::jwt::init_jwt_keys;
use transaction_service::workers::webhook::WebhookWorker;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use transaction_service::middleware::rate_limit::{spawn_cleanup_task, RateLimiter};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_simple_tracing()?;

    dotenv::dotenv().ok();

    info!("Starting Transaction Service"); // Add println for debugging
    debug!("DEBUG: Service starting..."); // Add stderr output
    init_jwt_keys().expect("Failed to initialize JWT keys");
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = get_pool(database_url, 5).await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    info!("Migrations done");
    let state = AppState::builder().db(pool.clone()).build();

    let rate_limiter = RateLimiter::new(100,100);
    spawn_cleanup_task(rate_limiter.clone());

    let webhook_worker = WebhookWorker::new(pool.clone(), state.services().webhook_service());
    tokio::spawn(async move {
        webhook_worker.start().await;
    });

    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .nest("/api/v1", api_v1_routes(state.clone(), rate_limiter))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state);

    let port = std::env::var("APP_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("APP_PORT must be a valid port number");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app).await?;

    Ok(())
}

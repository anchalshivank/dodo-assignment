use crate::error::AppError;
use opentelemetry::global;
use opentelemetry_otlp::{SpanExporter, WithExportConfig};
use opentelemetry_sdk::trace::SdkTracerProvider;
use opentelemetry_sdk::Resource;
use tracing::{error, info};
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::Registry;

pub fn init_simple_tracing() -> Result<(), Box<dyn std::error::Error>> {
    use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

    let otlp_endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:4318".to_string());

    let service_name = std::env::var("OTEL_EXPORTER_SERVICE_NAME")
        .unwrap_or_else(|_| "transaction-service".to_string());

    info!(
        "Initializing OpenTelemetry with endpoint: {}",
        otlp_endpoint
    );

    let fmt_layer = fmt::layer()
        .json()
        .with_target(true)
        .with_target(true)
        .with_thread_ids(true)
        .with_thread_names(true);

    let filter_layer = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info, transaction_service=debug".into());
    let exporter_builder = SpanExporter::builder()
        .with_http() // Use HTTP, not gRPC/Tonic
        .with_endpoint(format!("{}/v1/traces", otlp_endpoint))
        .build();

    match exporter_builder {
        Ok(exporter) => {
            let provider = SdkTracerProvider::builder()
                .with_resource(Resource::builder().with_service_name(service_name).build())
                .with_batch_exporter(exporter)
                .build();

            global::set_tracer_provider(provider);

            let tracer = global::tracer("transaction_service");

            let otel_layer = OpenTelemetryLayer::new(tracer);

            Registry::default()
                .with(filter_layer)
                .with(fmt_layer)
                .with(otel_layer)
                .try_init()
                .map_err(|e| AppError::Internal(e.to_string()))?;

            info!("Tracing initialized with otlp exporter");

            Ok(())
        }
        Err(error) => {
            error!("Failed to create OTEL export tracer: {}", error);
            info!("Falling back to stdout-only logging");

            Registry::default()
                .with(filter_layer)
                .with(fmt_layer)
                .try_init()
                .map_err(|e| AppError::Internal(e.to_string()))?;

            info!("Tracing initialized (stdout only)");
            Ok(())
        }
    }
}

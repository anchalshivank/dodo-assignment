use crate::models::RequestContext;
use axum::{extract::Request, middleware::Next, response::Response};
use opentelemetry::global;
use opentelemetry::trace::TraceContextExt;
use tracing::{info_span, Instrument};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use uuid::Uuid;

pub async fn observability_middleware(request: Request, next: Next) -> Response {
    let correlation_id = extract_correlation_id(&request);

    let parent_context = global::get_text_map_propagator(|propagator| {
        propagator.extract(&RequestHeaderExtractor::new(&request))
    });

    let span = info_span!(
        "http_request",
        http.method = %request.method(),
        http.route = request.uri().path(),
        correlation_id = %correlation_id,
        otel.trace_id = tracing::field::Empty,
        otel.span_id = tracing::field::Empty,
    );

    span.set_parent(parent_context)
        .expect("Cannot set span as parent");

    let context = span.context();
    let span_ref = context.span();
    let span_context = span_ref.span_context();
    let trace_id = span_context.trace_id().to_string();

    span.record("otel.trace_id", &tracing::field::display(&trace_id));

    let request_context = RequestContext {
        trace_id: trace_id.clone().into(),
        correlation_id: correlation_id.clone().into(),
    };

    let mut request = request;
    request.extensions_mut().insert(request_context);

    let response = next.run(request).instrument(span).await;

    let mut response = response;
    response
        .headers_mut()
        .insert("X-Correlation-ID", correlation_id.parse().unwrap());

    response
}

struct RequestHeaderExtractor<'a> {
    request: &'a Request,
}

impl<'a> RequestHeaderExtractor<'a> {
    fn new(request: &'a Request) -> Self {
        Self { request }
    }
}

impl<'a> opentelemetry::propagation::Extractor for RequestHeaderExtractor<'a> {
    fn get(&self, key: &str) -> Option<&str> {
        self.request
            .headers()
            .get(key)
            .and_then(|h| h.to_str().ok())
    }

    fn keys(&self) -> Vec<&str> {
        self.request.headers().keys().map(|k| k.as_str()).collect()
    }
}

fn extract_correlation_id(request: &Request) -> String {
    request
        .headers()
        .get("X-Correlation-ID")
        .or_else(|| request.headers().get("X-Request-ID"))
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

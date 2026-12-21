use crate::config::SnailConfig;
use axum::{
    Router,
    http::{HeaderValue, Request},
};
use std::{sync::Arc, time::Duration};
use tower_http::{
    classify::ServerErrorsFailureClass,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    sensitive_headers::SetSensitiveRequestHeadersLayer,
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

#[derive(Clone)]
pub struct SnailServer {
    pub config: Arc<SnailConfig>,
}

impl SnailServer {
    pub fn new(config: SnailConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }

    pub fn router(self, app: Router) -> Router {
        let app = app
            .layer(SetResponseHeaderLayer::overriding(
                axum::http::header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                axum::http::header::X_FRAME_OPTIONS,
                HeaderValue::from_static("DENY"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                axum::http::header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(
                    "default-src 'self'; style-src 'self'; frame-ancestors 'none'; base-uri 'none'",
                ),
            ))
            .layer(TimeoutLayer::with_status_code(
                axum::http::StatusCode::REQUEST_TIMEOUT,
                Duration::from_secs(30),
            ))
            .layer(SetSensitiveRequestHeadersLayer::new(std::iter::once(
                axum::http::header::AUTHORIZATION,
            )))
            .layer(PropagateRequestIdLayer::x_request_id())
            .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
            .layer(
                TraceLayer::new_for_http()
                    .make_span_with(|request: &Request<_>| {
                        tracing::info_span!(
                            "http_request",
                            method = %request.method(),
                            uri = %request.uri(),
                            request_id = tracing::field::Empty,
                        )
                    })
                    .on_failure(
                        |error: ServerErrorsFailureClass,
                         latency: Duration,
                         _span: &tracing::Span| {
                            tracing::warn!(
                                ?error,
                                latency_ms = latency.as_millis(),
                                "request failed"
                            );
                        },
                    ),
            );
        if self.config.environment == "production" {
            app.layer(SetResponseHeaderLayer::overriding(
                axum::http::header::STRICT_TRANSPORT_SECURITY,
                HeaderValue::from_static("max-age=31536000; includeSubDomains"),
            ))
        } else {
            app
        }
    }
}

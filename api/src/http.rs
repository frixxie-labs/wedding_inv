use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{MatchedPath, Request},
    http::{HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::json;
use sqlx::PgPool;
use tower_governor::{
    GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};
use tower_http::{set_header::SetResponseHeaderLayer, trace::TraceLayer};

use crate::{health, invitations, rsvp};

/// Expected API failures. The JSON body carries a stable code the web app
/// maps to localized text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    NotFound,
    NotInvited,
    DeadlinePassed,
    Invalid,
    Internal,
}

impl ApiError {
    pub fn internal(err: &dyn std::error::Error) -> Self {
        tracing::error!(error = %err, "internal error");
        Self::Internal
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::NotInvited => (StatusCode::UNPROCESSABLE_ENTITY, "not_invited"),
            Self::DeadlinePassed => (StatusCode::UNPROCESSABLE_ENTITY, "deadline_passed"),
            Self::Invalid => (StatusCode::UNPROCESSABLE_ENTITY, "invalid"),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        };
        (status, Json(json!({ "error": code }))).into_response()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RateLimit {
    pub replenish_every_ms: u64,
    pub burst: u32,
}

impl Default for RateLimit {
    fn default() -> Self {
        Self {
            replenish_every_ms: 500,
            burst: 30,
        }
    }
}

/// The public API router. All routes live under `/api` so one origin can
/// route `/api/*` here and everything else to the web app.
///
/// # Panics
/// If the rate limit is zero.
pub fn router(pool: PgPool, rate_limit: RateLimit) -> Router {
    // Keyed by client IP from X-Forwarded-For/X-Real-IP (set by the Ingress
    // or the web app), falling back to the peer address.
    let governor = Arc::new(
        GovernorConfigBuilder::default()
            .per_millisecond(rate_limit.replenish_every_ms)
            .burst_size(rate_limit.burst)
            .key_extractor(SmartIpKeyExtractor)
            .finish()
            .expect("rate limit must be non-zero"),
    );

    let invitation_routes = Router::new()
        .route("/invitations/{token}", get(invitations::http::get))
        .route(
            "/invitations/{token}/rsvp",
            axum::routing::put(rsvp::http::put),
        )
        .layer(GovernorLayer::new(governor));

    let api = Router::new()
        .route("/health", get(health::check))
        .merge(invitation_routes);

    Router::new()
        .nest("/api", api)
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex, nofollow"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        // Log the route template, never the concrete URI: it contains tokens.
        .layer(TraceLayer::new_for_http().make_span_with(|req: &Request| {
            let route = req
                .extensions()
                .get::<MatchedPath>()
                .map_or("<unmatched>", MatchedPath::as_str);
            tracing::info_span!("request", method = %req.method(), route)
        }))
        .with_state(pool)
}

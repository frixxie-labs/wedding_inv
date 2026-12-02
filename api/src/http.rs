use axum::{
    Router,
    http::{HeaderName, HeaderValue, header},
    routing::get,
};
use sqlx::PgPool;
use tower_http::{set_header::SetResponseHeaderLayer, trace::TraceLayer};

use crate::health;

/// The public API router. All routes live under `/api` so one origin can
/// route `/api/*` here and everything else to the web app.
pub fn router(pool: PgPool) -> Router {
    let api = Router::new().route("/health", get(health::check));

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
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}

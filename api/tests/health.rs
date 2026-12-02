use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

#[sqlx::test]
async fn health_reports_ok_when_database_is_reachable(pool: PgPool) {
    let response = wedding::http::router(pool, wedding::http::RateLimit::default())
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), 200);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], br#"{"status":"ok","database":"ok"}"#);
}

#[sqlx::test]
async fn responses_carry_privacy_headers(pool: PgPool) {
    let response = wedding::http::router(pool, wedding::http::RateLimit::default())
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    let headers = response.headers();
    assert_eq!(headers["x-robots-tag"], "noindex, nofollow");
    assert_eq!(headers["referrer-policy"], "no-referrer");
}

#[sqlx::test]
async fn health_reports_unavailable_when_database_is_down(pool: PgPool) {
    pool.close().await;
    let response = wedding::http::router(pool, wedding::http::RateLimit::default())
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), 503);
}

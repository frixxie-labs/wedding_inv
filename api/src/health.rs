use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Unavailable,
}

#[derive(Debug, Serialize)]
pub struct Health {
    pub status: Status,
    pub database: Status,
}

pub async fn check(State(pool): State<PgPool>) -> (StatusCode, Json<Health>) {
    let database_ok = sqlx::query("SELECT 1").execute(&pool).await.is_ok();
    if database_ok {
        (
            StatusCode::OK,
            Json(Health {
                status: Status::Ok,
                database: Status::Ok,
            }),
        )
    } else {
        tracing::warn!("health check: database unavailable");
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(Health {
                status: Status::Unavailable,
                database: Status::Unavailable,
            }),
        )
    }
}

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::{Token, find};
use crate::http::ApiError;

pub async fn get(State(pool): State<PgPool>, Path(token): Path<String>) -> Response {
    let Some(token) = Token::parse(&token) else {
        return ApiError::NotFound.into_response();
    };
    match find(&pool, &token.digest(), OffsetDateTime::now_utc()).await {
        Ok(Some(invitation)) => (StatusCode::OK, Json(invitation)).into_response(),
        Ok(None) => ApiError::NotFound.into_response(),
        Err(err) => ApiError::internal(&err).into_response(),
    }
}

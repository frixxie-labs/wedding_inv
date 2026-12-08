use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::{ApplyError, RsvpError, Submission, apply};
use crate::{http::ApiError, invitations::Token};

pub async fn put(
    State(pool): State<PgPool>,
    Path(token): Path<String>,
    body: Result<Json<Submission>, JsonRejection>,
) -> Response {
    let Some(token) = Token::parse(&token) else {
        return ApiError::NotFound.into_response();
    };
    let Ok(Json(submission)) = body else {
        return ApiError::Invalid.into_response();
    };
    match apply(
        &pool,
        &token.digest(),
        &submission,
        OffsetDateTime::now_utc(),
    )
    .await
    {
        Ok(invitation) => (StatusCode::OK, Json(invitation)).into_response(),
        Err(ApplyError::NotFound) => ApiError::NotFound.into_response(),
        Err(ApplyError::Rejected(err)) => ApiError::from(err).into_response(),
        Err(ApplyError::Database(err)) => ApiError::internal(&err).into_response(),
    }
}

impl From<RsvpError> for ApiError {
    fn from(err: RsvpError) -> Self {
        match err {
            RsvpError::UnknownGuest | RsvpError::NotInvited => Self::NotInvited,
            RsvpError::Duplicate | RsvpError::TooLong | RsvpError::StayOutOfOrder => Self::Invalid,
            RsvpError::DeadlinePassed => Self::DeadlinePassed,
        }
    }
}

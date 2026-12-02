//! Events guests can be invited to. Descriptive content lives in the web app;
//! the database keeps the stable ID, date and RSVP deadline.

use sqlx::{FromRow, PgPool};
use time::{Date, OffsetDateTime};

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Event {
    pub id: String,
    pub starts_on: Date,
    pub rsvp_deadline: Option<OffsetDateTime>,
}

pub async fn list(pool: &PgPool) -> sqlx::Result<Vec<Event>> {
    sqlx::query_as("SELECT id, starts_on, rsvp_deadline FROM event ORDER BY starts_on, id")
        .fetch_all(pool)
        .await
}

/// Sets or clears (`None`) the deadline. Returns `false` for an unknown event.
pub async fn set_deadline(
    pool: &PgPool,
    event: &str,
    deadline: Option<OffsetDateTime>,
) -> sqlx::Result<bool> {
    let updated = sqlx::query("UPDATE event SET rsvp_deadline = $2 WHERE id = $1")
        .bind(event)
        .bind(deadline)
        .execute(pool)
        .await?;
    Ok(updated.rows_affected() == 1)
}

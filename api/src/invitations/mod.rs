//! Private invitation links and the guest-facing view of one invitation group.

pub mod http;
mod token;

use serde::Serialize;
use sqlx::{FromRow, PgExecutor, PgPool};
use time::{Date, OffsetDateTime, PrimitiveDateTime};

use crate::rsvp::{self, Attendance, Stay};
pub use token::{Token, TokenDigest};

#[derive(Debug, Serialize)]
pub struct Invitation {
    #[serde(skip)]
    pub group_id: i64,
    /// Internal label chosen by the couple; never shown to guests.
    #[serde(skip)]
    pub label: String,
    pub guests: Vec<GuestView>,
    pub events: Vec<EventView>,
    pub stay: Stay,
    /// A greeting to the couple from the whole group.
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct GuestView {
    pub id: i64,
    pub name: String,
    pub dietary: String,
    pub responses: Vec<ResponseView>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ResponseView {
    #[serde(skip)]
    pub guest_id: i64,
    pub event_id: String,
    pub attendance: Attendance,
}

#[derive(Debug, Serialize)]
pub struct EventView {
    pub id: String,
    /// ISO date, `YYYY-MM-DD`.
    pub starts_on: String,
    #[serde(with = "time::serde::rfc3339::option")]
    pub rsvp_deadline: Option<OffsetDateTime>,
    /// Whether this group may still change its answers for the event.
    pub open: bool,
}

#[derive(FromRow)]
struct GroupRow {
    id: i64,
    label: String,
    rsvp_reopened: bool,
    arrival: Option<PrimitiveDateTime>,
    departure: Option<PrimitiveDateTime>,
    note: String,
}

#[derive(FromRow)]
struct GuestRow {
    id: i64,
    name: String,
    dietary: String,
}

#[derive(FromRow)]
struct EventRow {
    id: String,
    starts_on: Date,
    rsvp_deadline: Option<OffsetDateTime>,
}

/// Loads the invitation for a token digest. Unknown and revoked tokens are
/// indistinguishable to the caller.
pub async fn find(
    pool: &PgPool,
    digest: &TokenDigest,
    now: OffsetDateTime,
) -> sqlx::Result<Option<Invitation>> {
    let Some(group) = sqlx::query_as::<_, GroupRow>(
        "SELECT id, label, rsvp_reopened, arrival, departure, note FROM invitation_group
         WHERE token_digest = $1 AND revoked_at IS NULL",
    )
    .bind(&digest.0[..])
    .fetch_optional(pool)
    .await?
    else {
        return Ok(None);
    };
    load(pool, group, now).await.map(Some)
}

async fn load<'e, E>(executor: E, group: GroupRow, now: OffsetDateTime) -> sqlx::Result<Invitation>
where
    E: PgExecutor<'e> + Copy,
{
    let guests = sqlx::query_as::<_, GuestRow>(
        "SELECT id, name, dietary FROM guest WHERE group_id = $1 ORDER BY id",
    )
    .bind(group.id)
    .fetch_all(executor)
    .await?;

    let responses = sqlx::query_as::<_, ResponseView>(
        "SELECT ei.guest_id, ei.event_id, ei.attendance
         FROM event_invitation ei JOIN guest g ON g.id = ei.guest_id
         WHERE g.group_id = $1 ORDER BY ei.guest_id, ei.event_id",
    )
    .bind(group.id)
    .fetch_all(executor)
    .await?;

    let events = sqlx::query_as::<_, EventRow>(
        "SELECT DISTINCT e.id, e.starts_on, e.rsvp_deadline
         FROM event e
         JOIN event_invitation ei ON ei.event_id = e.id
         JOIN guest g ON g.id = ei.guest_id
         WHERE g.group_id = $1 ORDER BY e.starts_on, e.id",
    )
    .bind(group.id)
    .fetch_all(executor)
    .await?;

    let mut responses = responses.into_iter().peekable();
    let guests = guests
        .into_iter()
        .map(|g| GuestView {
            responses: std::iter::from_fn(|| responses.next_if(|r| r.guest_id == g.id)).collect(),
            id: g.id,
            name: g.name,
            dietary: g.dietary,
        })
        .collect();

    let events = events
        .into_iter()
        .map(|e| EventView {
            open: rsvp::is_open(e.rsvp_deadline, group.rsvp_reopened, now),
            id: e.id,
            starts_on: e.starts_on.to_string(),
            rsvp_deadline: e.rsvp_deadline,
        })
        .collect();

    Ok(Invitation {
        group_id: group.id,
        label: group.label,
        guests,
        events,
        stay: Stay {
            arrival: group.arrival,
            departure: group.departure,
        },
        note: group.note,
    })
}

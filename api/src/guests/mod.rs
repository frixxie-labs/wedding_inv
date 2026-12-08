//! Couple-side management of invitation groups, guests and event eligibility.
//! Used by the `admin` CLI only; none of this is reachable over HTTP.

mod import;

use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;

use crate::invitations::Token;
use crate::rsvp::{Attendance, MAX_TEXT_CHARS};
pub use import::{ImportGroup, ImportReport, RowError, import_csv, parse_csv};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGuest {
    pub name: String,
    pub events: Vec<String>,
    pub dietary: String,
}

impl NewGuest {
    #[must_use]
    pub fn named(name: &str, events: &[&str]) -> Self {
        Self {
            name: name.to_owned(),
            events: events.iter().map(|e| (*e).to_owned()).collect(),
            dietary: String::new(),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct GuestEdit {
    pub name: Option<String>,
    pub dietary: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct GroupSummary {
    pub label: String,
    pub guests: i64,
    pub revoked: bool,
    pub reopened: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AdminError {
    #[error("no group labelled {0:?}")]
    GroupNotFound(String),
    #[error("no guest {0:?} in that group")]
    GuestNotFound(String),
    #[error("unknown event {0:?}")]
    EventNotFound(String),
    #[error("{0} already exists")]
    AlreadyExists(String),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

type Tx<'a> = Transaction<'a, Postgres>;

fn non_empty(field: &str, value: &str) -> Result<String, AdminError> {
    let value = value.trim();
    if value.is_empty() {
        Err(AdminError::Invalid(format!("{field} must not be empty")))
    } else {
        Ok(value.to_owned())
    }
}

fn bounded(field: &str, value: &str) -> Result<String, AdminError> {
    let value = value.trim();
    if value.chars().count() > MAX_TEXT_CHARS {
        Err(AdminError::Invalid(format!(
            "{field} is longer than {MAX_TEXT_CHARS} characters"
        )))
    } else {
        Ok(value.to_owned())
    }
}

fn unique_violation(err: sqlx::Error, what: impl Into<String>) -> AdminError {
    match &err {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AdminError::AlreadyExists(what.into())
        }
        _ => AdminError::Database(err),
    }
}

async fn group_id(tx: &mut Tx<'_>, label: &str) -> Result<i64, AdminError> {
    sqlx::query_scalar("SELECT id FROM invitation_group WHERE label = $1")
        .bind(label)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AdminError::GroupNotFound(label.to_owned()))
}

async fn guest_id(tx: &mut Tx<'_>, label: &str, name: &str) -> Result<i64, AdminError> {
    let group = group_id(tx, label).await?;
    sqlx::query_scalar("SELECT id FROM guest WHERE group_id = $1 AND name = $2")
        .bind(group)
        .bind(name)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AdminError::GuestNotFound(name.to_owned()))
}

async fn ensure_event(tx: &mut Tx<'_>, event: &str) -> Result<(), AdminError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM event WHERE id = $1)")
        .bind(event)
        .fetch_one(&mut **tx)
        .await?;
    if exists {
        Ok(())
    } else {
        Err(AdminError::EventNotFound(event.to_owned()))
    }
}

async fn insert_guest(tx: &mut Tx<'_>, group: i64, guest: &NewGuest) -> Result<i64, AdminError> {
    let name = non_empty("guest name", &guest.name)?;
    let id = sqlx::query_scalar(
        "INSERT INTO guest (group_id, name, dietary) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(group)
    .bind(&name)
    .bind(bounded("dietary", &guest.dietary)?)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| unique_violation(e, format!("guest {name:?}")))?;
    for event in &guest.events {
        invite_id(tx, id, event).await?;
    }
    Ok(id)
}

async fn invite_id(tx: &mut Tx<'_>, guest: i64, event: &str) -> Result<(), AdminError> {
    ensure_event(tx, event).await?;
    sqlx::query(
        "INSERT INTO event_invitation (guest_id, event_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(guest)
    .bind(event)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Creates a group with its guests and returns the only copy of its token.
pub async fn create_group(
    pool: &PgPool,
    label: &str,
    guests: &[NewGuest],
) -> Result<Token, AdminError> {
    let mut tx = pool.begin().await?;
    let token = create_group_tx(&mut tx, label, "", guests).await?;
    tx.commit().await?;
    Ok(token)
}

async fn create_group_tx(
    tx: &mut Tx<'_>,
    label: &str,
    note: &str,
    guests: &[NewGuest],
) -> Result<Token, AdminError> {
    let label = non_empty("label", label)?;
    if guests.is_empty() {
        return Err(AdminError::Invalid(
            "a group needs at least one guest".into(),
        ));
    }
    let token = Token::generate();
    let group: i64 = sqlx::query_scalar(
        "INSERT INTO invitation_group (label, token_digest, note) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&label)
    .bind(&token.digest().0[..])
    .bind(bounded("note", note)?)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| unique_violation(e, format!("group {label:?}")))?;
    for guest in guests {
        insert_guest(tx, group, guest).await?;
    }
    Ok(token)
}

/// Issues a new token for the group (and un-revokes it). The old link stops working.
pub async fn rotate_link(pool: &PgPool, label: &str) -> Result<Token, AdminError> {
    let token = Token::generate();
    let updated = sqlx::query(
        "UPDATE invitation_group SET token_digest = $2, revoked_at = NULL WHERE label = $1",
    )
    .bind(label)
    .bind(&token.digest().0[..])
    .execute(pool)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AdminError::GroupNotFound(label.to_owned()));
    }
    Ok(token)
}

async fn update_group(pool: &PgPool, label: &str, sql: &'static str) -> Result<(), AdminError> {
    let updated = sqlx::query(sql).bind(label).execute(pool).await?;
    if updated.rows_affected() == 0 {
        Err(AdminError::GroupNotFound(label.to_owned()))
    } else {
        Ok(())
    }
}

pub async fn revoke_link(pool: &PgPool, label: &str) -> Result<(), AdminError> {
    update_group(
        pool,
        label,
        "UPDATE invitation_group SET revoked_at = now() WHERE label = $1",
    )
    .await
}

/// Lets the group change answers after deadlines (`true`) or stops that again.
pub async fn set_reopened(pool: &PgPool, label: &str, reopened: bool) -> Result<(), AdminError> {
    let sql = if reopened {
        "UPDATE invitation_group SET rsvp_reopened = true WHERE label = $1"
    } else {
        "UPDATE invitation_group SET rsvp_reopened = false WHERE label = $1"
    };
    update_group(pool, label, sql).await
}

pub async fn rename_group(pool: &PgPool, label: &str, new_label: &str) -> Result<(), AdminError> {
    let new_label = non_empty("label", new_label)?;
    let updated = sqlx::query("UPDATE invitation_group SET label = $2 WHERE label = $1")
        .bind(label)
        .bind(&new_label)
        .execute(pool)
        .await
        .map_err(|e| unique_violation(e, format!("group {new_label:?}")))?;
    if updated.rows_affected() == 0 {
        return Err(AdminError::GroupNotFound(label.to_owned()));
    }
    Ok(())
}

pub async fn remove_group(pool: &PgPool, label: &str) -> Result<(), AdminError> {
    update_group(pool, label, "DELETE FROM invitation_group WHERE label = $1").await
}

/// Sets the group's greeting to the couple. An empty note clears it.
pub async fn set_note(pool: &PgPool, label: &str, note: &str) -> Result<(), AdminError> {
    let updated = sqlx::query("UPDATE invitation_group SET note = $2 WHERE label = $1")
        .bind(label)
        .bind(bounded("note", note)?)
        .execute(pool)
        .await?;
    if updated.rows_affected() == 0 {
        return Err(AdminError::GroupNotFound(label.to_owned()));
    }
    Ok(())
}

pub async fn list_groups(pool: &PgPool) -> Result<Vec<GroupSummary>, AdminError> {
    Ok(sqlx::query_as(
        "SELECT g.label, count(gu.id) AS guests,
                g.revoked_at IS NOT NULL AS revoked, g.rsvp_reopened AS reopened
         FROM invitation_group g LEFT JOIN guest gu ON gu.group_id = g.id
         GROUP BY g.id ORDER BY g.label",
    )
    .fetch_all(pool)
    .await?)
}

pub async fn add_guest(pool: &PgPool, label: &str, guest: &NewGuest) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let group = group_id(&mut tx, label).await?;
    insert_guest(&mut tx, group, guest).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn edit_guest(
    pool: &PgPool,
    label: &str,
    name: &str,
    edit: &GuestEdit,
) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let id = guest_id(&mut tx, label, name).await?;
    let new_name = edit
        .name
        .as_deref()
        .map(|n| non_empty("guest name", n))
        .transpose()?;
    let dietary = edit
        .dietary
        .as_deref()
        .map(|d| bounded("dietary", d))
        .transpose()?;
    sqlx::query(
        "UPDATE guest SET name = coalesce($2, name), dietary = coalesce($3, dietary)
         WHERE id = $1",
    )
    .bind(id)
    .bind(&new_name)
    .bind(dietary)
    .execute(&mut *tx)
    .await
    .map_err(|e| unique_violation(e, format!("guest {:?}", new_name.unwrap_or_default())))?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove_guest(pool: &PgPool, label: &str, name: &str) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let id = guest_id(&mut tx, label, name).await?;
    sqlx::query("DELETE FROM guest WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn move_guest(
    pool: &PgPool,
    label: &str,
    name: &str,
    to_label: &str,
) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let id = guest_id(&mut tx, label, name).await?;
    let to = group_id(&mut tx, to_label).await?;
    sqlx::query("UPDATE guest SET group_id = $2 WHERE id = $1")
        .bind(id)
        .bind(to)
        .execute(&mut *tx)
        .await
        .map_err(|e| unique_violation(e, format!("guest {name:?} in {to_label:?}")))?;
    tx.commit().await?;
    Ok(())
}

pub async fn invite(pool: &PgPool, label: &str, name: &str, event: &str) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let id = guest_id(&mut tx, label, name).await?;
    invite_id(&mut tx, id, event).await?;
    tx.commit().await?;
    Ok(())
}

/// Removes the guest's invitation to an event, including any answer.
pub async fn uninvite(
    pool: &PgPool,
    label: &str,
    name: &str,
    event: &str,
) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let id = guest_id(&mut tx, label, name).await?;
    ensure_event(&mut tx, event).await?;
    sqlx::query("DELETE FROM event_invitation WHERE guest_id = $1 AND event_id = $2")
        .bind(id)
        .bind(event)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Corrects a guest's answer. Unlike guests, the couple may reset to pending.
pub async fn set_attendance(
    pool: &PgPool,
    label: &str,
    name: &str,
    event: &str,
    attendance: Attendance,
    now: OffsetDateTime,
) -> Result<(), AdminError> {
    let mut tx = pool.begin().await?;
    let id = guest_id(&mut tx, label, name).await?;
    ensure_event(&mut tx, event).await?;
    let responded_at = (attendance != Attendance::Pending).then_some(now);
    let updated = sqlx::query(
        "UPDATE event_invitation SET attendance = $3, responded_at = $4
         WHERE guest_id = $1 AND event_id = $2",
    )
    .bind(id)
    .bind(event)
    .bind(attendance)
    .bind(responded_at)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AdminError::Invalid(format!(
            "{name:?} is not invited to {event:?}"
        )));
    }
    tx.commit().await?;
    Ok(())
}

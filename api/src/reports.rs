//! Read models for the couple: the guest list with answers per event, and
//! the counts derived from it. The CLI and the Excel export share these so
//! their totals always agree.

use std::collections::BTreeMap;

use sqlx::{FromRow, PgPool};
use time::{PrimitiveDateTime, macros::format_description};

use crate::rsvp::{Attendance, Stay};

/// One guest with their status for every event. An event missing from
/// `attendance` means the guest is not invited to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestLine {
    pub group: String,
    pub name: String,
    pub dietary: String,
    /// The group's greeting, repeated for each guest in it.
    pub note: String,
    pub attendance: BTreeMap<String, Attendance>,
    /// The group's travel dates, repeated for each guest in it.
    pub stay: Stay,
}

/// A local date and time as `YYYY-MM-DD HH:MM`, or empty when unknown.
#[must_use]
pub fn local_time_text(value: Option<PrimitiveDateTime>) -> String {
    value
        .and_then(|v| {
            v.format(format_description!("[year]-[month]-[day] [hour]:[minute]"))
                .ok()
        })
        .unwrap_or_default()
}

impl GuestLine {
    #[must_use]
    pub fn status(&self, event: &str) -> Option<Attendance> {
        self.attendance.get(event).copied()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub pending: usize,
    pub attending: usize,
    pub declined: usize,
    pub not_invited: usize,
}

impl Counts {
    #[must_use]
    pub fn invited(&self) -> usize {
        self.pending + self.attending + self.declined
    }
}

/// Counts per event, keyed by event ID.
pub type Summary = BTreeMap<String, Counts>;

#[must_use]
pub fn summarize(guests: &[GuestLine], events: &[String]) -> Summary {
    events
        .iter()
        .map(|event| {
            let counts = guests.iter().fold(Counts::default(), |mut c, g| {
                match g.status(event) {
                    None => c.not_invited += 1,
                    Some(Attendance::Pending) => c.pending += 1,
                    Some(Attendance::Attending) => c.attending += 1,
                    Some(Attendance::Declined) => c.declined += 1,
                }
                c
            });
            (event.clone(), counts)
        })
        .collect()
}

#[derive(FromRow)]
struct Row {
    guest_id: i64,
    group_label: String,
    name: String,
    dietary: String,
    note: String,
    arrival: Option<PrimitiveDateTime>,
    departure: Option<PrimitiveDateTime>,
    event_id: Option<String>,
    attendance: Option<Attendance>,
}

/// All guests ordered by group and name, from the current database state.
pub async fn guest_lines(pool: &PgPool) -> sqlx::Result<Vec<GuestLine>> {
    let rows = sqlx::query_as::<_, Row>(
        "SELECT gu.id AS guest_id, g.label AS group_label, gu.name, gu.dietary, g.note,
                g.arrival, g.departure, ei.event_id, ei.attendance
         FROM guest gu
         JOIN invitation_group g ON g.id = gu.group_id
         LEFT JOIN event_invitation ei ON ei.guest_id = gu.id
         ORDER BY g.label, gu.name, gu.id",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .chunk_by(|a, b| a.guest_id == b.guest_id)
        .map(|rows| GuestLine {
            group: rows[0].group_label.clone(),
            name: rows[0].name.clone(),
            dietary: rows[0].dietary.clone(),
            note: rows[0].note.clone(),
            attendance: rows
                .iter()
                .filter_map(|r| Some((r.event_id.clone()?, r.attendance?)))
                .collect(),
            stay: Stay {
                arrival: rows[0].arrival,
                departure: rows[0].departure,
            },
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const EVENTS: [&str; 2] = ["day1", "day2"];

    fn guest_line() -> impl Strategy<Value = GuestLine> {
        let status = prop::option::of(prop::sample::select(Attendance::ALL.to_vec()));
        (status.clone(), status).prop_map(|(d1, d2)| GuestLine {
            group: "g".into(),
            name: "n".into(),
            dietary: String::new(),
            note: String::new(),
            attendance: EVENTS
                .iter()
                .zip([d1, d2])
                .filter_map(|(e, s)| s.map(|s| ((*e).to_owned(), s)))
                .collect(),
            stay: Stay::default(),
        })
    }

    proptest! {
        #[test]
        fn counts_reconcile_with_individual_statuses(guests in prop::collection::vec(guest_line(), 0..50)) {
            let events: Vec<String> = EVENTS.iter().map(|e| (*e).to_owned()).collect();
            let summary = summarize(&guests, &events);

            for event in &events {
                let counts = summary[event];
                let count = |s: Option<Attendance>| guests.iter().filter(|g| g.status(event) == s).count();
                prop_assert_eq!(counts.invited() + counts.not_invited, guests.len());
                prop_assert_eq!(counts.attending, count(Some(Attendance::Attending)));
                prop_assert_eq!(counts.declined, count(Some(Attendance::Declined)));
                prop_assert_eq!(counts.pending, count(Some(Attendance::Pending)));
                prop_assert_eq!(counts.not_invited, count(None));
            }
        }
    }
}

//! RSVP rules: which answers a group may submit, and when.
//!
//! The pure core ([`plan`], [`is_open`]) decides what a submission changes;
//! [`apply`] is the shell that loads the context and writes the result.

pub mod http;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::invitations::{self, Invitation, TokenDigest};

pub const MAX_TEXT_CHARS: usize = 500;

time::serde::format_description!(
    local_minute,
    PrimitiveDateTime,
    "[year]-[month]-[day]T[hour]:[minute]"
);

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(type_name = "attendance", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Attendance {
    Pending,
    Attending,
    Declined,
}

impl Attendance {
    pub const ALL: [Self; 3] = [Self::Pending, Self::Attending, Self::Declined];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Attending => "attending",
            Self::Declined => "declined",
        }
    }
}

/// What a guest can answer. Guests cannot set themselves back to pending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    Attending,
    Declined,
}

impl From<Answer> for Attendance {
    fn from(answer: Answer) -> Self {
        match answer {
            Answer::Attending => Self::Attending,
            Answer::Declined => Self::Declined,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub guests: Vec<GuestReply>,
    /// The group's travel dates. `None` leaves the saved dates unchanged.
    #[serde(default)]
    pub stay: Option<Stay>,
    /// A greeting to the couple from the whole group. `None` leaves it unchanged.
    #[serde(default)]
    pub note: Option<String>,
}

/// When an invitation group arrives in and leaves Kraków, in local time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stay {
    #[serde(default, with = "local_minute::option")]
    pub arrival: Option<PrimitiveDateTime>,
    #[serde(default, with = "local_minute::option")]
    pub departure: Option<PrimitiveDateTime>,
}

impl Stay {
    fn is_ordered(self) -> bool {
        match (self.arrival, self.departure) {
            (Some(arrival), Some(departure)) => arrival <= departure,
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuestReply {
    pub guest_id: i64,
    #[serde(default)]
    pub dietary: String,
    #[serde(default)]
    pub responses: Vec<EventReply>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventReply {
    pub event_id: String,
    pub attendance: Answer,
}

/// What the server knows about the group when a submission arrives.
#[derive(Debug, Clone)]
pub struct Context {
    /// Every guest in the group, mapped to the events they are invited to.
    pub invitations: BTreeMap<i64, BTreeSet<String>>,
    pub deadlines: HashMap<String, Option<OffsetDateTime>>,
    pub reopened: bool,
    pub now: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestDetails {
    pub guest_id: i64,
    pub dietary: String,
}

/// The validated changes a submission makes, in a canonical order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub details: Vec<GuestDetails>,
    pub answers: Vec<(i64, String, Answer)>,
    pub stay: Option<Stay>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RsvpError {
    #[error("guest is not part of this invitation")]
    UnknownGuest,
    #[error("guest is not invited to this event")]
    NotInvited,
    #[error("the same guest or answer appears more than once")]
    Duplicate,
    #[error("text is longer than {MAX_TEXT_CHARS} characters")]
    TooLong,
    #[error("the RSVP deadline has passed")]
    DeadlinePassed,
    #[error("departure is before arrival")]
    StayOutOfOrder,
}

#[must_use]
pub fn is_open(deadline: Option<OffsetDateTime>, reopened: bool, now: OffsetDateTime) -> bool {
    reopened || deadline.is_none_or(|d| now <= d)
}

/// Validates a submission against the group's invitations and deadlines.
///
/// # Errors
/// Returns the first rule the submission breaks; nothing is changed then.
pub fn plan(submission: &Submission, ctx: &Context) -> Result<Plan, RsvpError> {
    let open = |event: &str| {
        is_open(
            ctx.deadlines.get(event).copied().flatten(),
            ctx.reopened,
            ctx.now,
        )
    };

    let mut seen_guests = HashSet::new();
    let mut plan = Plan::default();

    for reply in &submission.guests {
        let invited = ctx
            .invitations
            .get(&reply.guest_id)
            .ok_or(RsvpError::UnknownGuest)?;
        if !seen_guests.insert(reply.guest_id) {
            return Err(RsvpError::Duplicate);
        }

        let dietary = reply.dietary.trim();
        if dietary.chars().count() > MAX_TEXT_CHARS {
            return Err(RsvpError::TooLong);
        }
        if !invited.iter().any(|e| open(e)) {
            return Err(RsvpError::DeadlinePassed);
        }
        plan.details.push(GuestDetails {
            guest_id: reply.guest_id,
            dietary: dietary.to_owned(),
        });

        let mut seen_events = HashSet::new();
        for answer in &reply.responses {
            if !invited.contains(&answer.event_id) {
                return Err(RsvpError::NotInvited);
            }
            if !seen_events.insert(&answer.event_id) {
                return Err(RsvpError::Duplicate);
            }
            if !open(&answer.event_id) {
                return Err(RsvpError::DeadlinePassed);
            }
            plan.answers
                .push((reply.guest_id, answer.event_id.clone(), answer.attendance));
        }
    }

    plan.details.sort_by_key(|d| d.guest_id);
    plan.answers.sort();

    if let Some(stay) = submission.stay
        && !stay.is_ordered()
    {
        return Err(RsvpError::StayOutOfOrder);
    }
    let note = submission.note.as_deref().map(str::trim);
    if note.is_some_and(|n| n.chars().count() > MAX_TEXT_CHARS) {
        return Err(RsvpError::TooLong);
    }
    let changes_group = submission.stay.is_some() || note.is_some();
    if changes_group && !ctx.invitations.values().flatten().any(|e| open(e)) {
        return Err(RsvpError::DeadlinePassed);
    }
    plan.stay = submission.stay;
    plan.note = note.map(str::to_owned);
    Ok(plan)
}

#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    #[error("invitation not found")]
    NotFound,
    #[error(transparent)]
    Rejected(#[from] RsvpError),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(FromRow)]
struct InvitationRow {
    guest_id: i64,
    event_id: String,
    rsvp_deadline: Option<OffsetDateTime>,
}

/// Applies a submission for the group owning `digest` in one transaction,
/// then returns the updated invitation.
///
/// # Errors
/// [`ApplyError::NotFound`] for unknown or revoked tokens, [`ApplyError::Rejected`]
/// when the submission breaks a rule. Nothing is written on error.
pub async fn apply(
    pool: &PgPool,
    digest: &TokenDigest,
    submission: &Submission,
    now: OffsetDateTime,
) -> Result<Invitation, ApplyError> {
    let mut tx = pool.begin().await?;

    let (group_id, reopened): (i64, bool) = sqlx::query_as(
        "SELECT id, rsvp_reopened FROM invitation_group
         WHERE token_digest = $1 AND revoked_at IS NULL FOR UPDATE",
    )
    .bind(&digest.0[..])
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApplyError::NotFound)?;

    let guest_ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM guest WHERE group_id = $1")
        .bind(group_id)
        .fetch_all(&mut *tx)
        .await?;
    let rows = sqlx::query_as::<_, InvitationRow>(
        "SELECT ei.guest_id, ei.event_id, e.rsvp_deadline
         FROM event_invitation ei
         JOIN guest g ON g.id = ei.guest_id
         JOIN event e ON e.id = ei.event_id
         WHERE g.group_id = $1",
    )
    .bind(group_id)
    .fetch_all(&mut *tx)
    .await?;

    let mut invitations: BTreeMap<i64, BTreeSet<String>> = guest_ids
        .into_iter()
        .map(|id| (id, BTreeSet::new()))
        .collect();
    let mut deadlines = HashMap::new();
    for row in rows {
        deadlines.insert(row.event_id.clone(), row.rsvp_deadline);
        invitations
            .entry(row.guest_id)
            .or_default()
            .insert(row.event_id);
    }
    let ctx = Context {
        invitations,
        deadlines,
        reopened,
        now,
    };

    let plan = plan(submission, &ctx)?;

    for d in &plan.details {
        sqlx::query("UPDATE guest SET dietary = $2 WHERE id = $1")
            .bind(d.guest_id)
            .bind(&d.dietary)
            .execute(&mut *tx)
            .await?;
    }
    for (guest_id, event_id, answer) in &plan.answers {
        sqlx::query(
            "UPDATE event_invitation SET attendance = $3, responded_at = $4
             WHERE guest_id = $1 AND event_id = $2",
        )
        .bind(guest_id)
        .bind(event_id)
        .bind(Attendance::from(*answer))
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    if let Some(stay) = plan.stay {
        sqlx::query("UPDATE invitation_group SET arrival = $2, departure = $3 WHERE id = $1")
            .bind(group_id)
            .bind(stay.arrival)
            .bind(stay.departure)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(note) = &plan.note {
        sqlx::query("UPDATE invitation_group SET note = $2 WHERE id = $1")
            .bind(group_id)
            .bind(note)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    invitations::find(pool, digest, now)
        .await?
        .ok_or(ApplyError::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use time::macros::datetime;

    const NOW: OffsetDateTime = datetime!(2027-05-01 12:00 UTC);
    const EVENTS: [&str; 2] = ["day1", "day2"];

    fn context(invitations: BTreeMap<i64, BTreeSet<String>>) -> Context {
        Context {
            invitations,
            deadlines: EVENTS.iter().map(|e| ((*e).to_owned(), None)).collect(),
            reopened: false,
            now: NOW,
        }
    }

    /// A household of 1–4 guests, each invited to a non-empty subset of events.
    fn household() -> impl Strategy<Value = BTreeMap<i64, BTreeSet<String>>> {
        prop::collection::vec(prop::sample::subsequence(EVENTS.to_vec(), 1..=2), 1..=4).prop_map(
            |guests| {
                (1..)
                    .zip(guests)
                    .map(|(id, events)| (id, events.into_iter().map(str::to_owned).collect()))
                    .collect()
            },
        )
    }

    /// A valid submission: some guests answer some of their invited events.
    fn household_and_submission()
    -> impl Strategy<Value = (BTreeMap<i64, BTreeSet<String>>, Submission)> {
        household().prop_flat_map(|invitations| {
            let replies: Vec<_> = invitations
                .iter()
                .map(|(id, events)| {
                    let id = *id;
                    let events: Vec<String> = events.iter().cloned().collect();
                    (
                        any::<bool>(),
                        prop::sample::subsequence(events.clone(), 0..=events.len()),
                        prop::collection::vec(
                            prop_oneof![Just(Answer::Attending), Just(Answer::Declined)],
                            2,
                        ),
                    )
                        .prop_map(move |(include, events, answers)| {
                            include.then(|| GuestReply {
                                guest_id: id,
                                dietary: String::new(),
                                responses: events
                                    .into_iter()
                                    .zip(answers)
                                    .map(|(event_id, attendance)| EventReply {
                                        event_id,
                                        attendance,
                                    })
                                    .collect(),
                            })
                        })
                })
                .collect();
            (
                Just(invitations),
                replies.prop_map(|r| Submission {
                    guests: r.into_iter().flatten().collect(),
                    stay: None,
                    note: None,
                }),
            )
        })
    }

    proptest! {
        #[test]
        fn answers_change_exactly_the_submitted_guest_event_pairs(
            (invitations, submission) in household_and_submission()
        ) {
            let plan = plan(&submission, &context(invitations)).unwrap();

            let mut submitted: Vec<_> = submission.guests.iter()
                .flat_map(|g| g.responses.iter().map(|r| (g.guest_id, r.event_id.clone(), r.attendance)))
                .collect();
            submitted.sort();
            prop_assert_eq!(plan.answers, submitted);
        }

        #[test]
        fn plan_does_not_depend_on_submission_order(
            (invitations, submission) in household_and_submission(),
            seed in any::<u64>(),
        ) {
            let ctx = context(invitations);
            let mut shuffled = submission.clone();
            shuffled.guests.reverse();
            for g in &mut shuffled.guests {
                let n = g.responses.len().max(1);
                g.responses.rotate_left(usize::try_from(seed).unwrap_or(0) % n);
            }
            prop_assert_eq!(plan(&submission, &ctx), plan(&shuffled, &ctx));
        }

        #[test]
        fn answering_an_uninvited_event_is_rejected(invitations in household()) {
            let (guest_id, invited) = invitations.iter().next().unwrap();
            let uninvited = EVENTS.iter().find(|e| !invited.contains(**e));
            prop_assume!(uninvited.is_some());
            let submission = Submission { guests: vec![GuestReply {
                guest_id: *guest_id,
                dietary: String::new(),
                responses: vec![EventReply { event_id: (*uninvited.unwrap()).to_owned(), attendance: Answer::Declined }],
            }], stay: None, note: None };
            prop_assert_eq!(plan(&submission, &context(invitations)), Err(RsvpError::NotInvited));
        }

        #[test]
        fn open_iff_reopened_or_before_deadline(
            offset_minutes in -10_000i64..10_000,
            has_deadline in any::<bool>(),
            reopened in any::<bool>(),
        ) {
            let deadline = has_deadline.then(|| NOW + time::Duration::minutes(offset_minutes));
            let expected = reopened || !has_deadline || offset_minutes >= 0;
            prop_assert_eq!(is_open(deadline, reopened, NOW), expected);
        }
    }

    fn one_guest(events: &[&str]) -> Context {
        context(BTreeMap::from([(
            1,
            events.iter().map(|e| (*e).to_owned()).collect(),
        )]))
    }

    fn reply(guest_id: i64, responses: &[(&str, Answer)]) -> GuestReply {
        GuestReply {
            guest_id,
            dietary: String::new(),
            responses: responses
                .iter()
                .map(|(e, a)| EventReply {
                    event_id: (*e).to_owned(),
                    attendance: *a,
                })
                .collect(),
        }
    }

    #[test]
    fn unknown_guest_is_rejected() {
        let submission = Submission {
            guests: vec![reply(99, &[])],
            stay: None,
            note: None,
        };
        assert_eq!(
            plan(&submission, &one_guest(&EVENTS)),
            Err(RsvpError::UnknownGuest)
        );
    }

    #[test]
    fn duplicate_answers_are_rejected() {
        let submission = Submission {
            guests: vec![reply(
                1,
                &[("day1", Answer::Attending), ("day1", Answer::Declined)],
            )],
            stay: None,
            note: None,
        };
        assert_eq!(
            plan(&submission, &one_guest(&EVENTS)),
            Err(RsvpError::Duplicate)
        );
    }

    #[test]
    fn overlong_text_is_rejected() {
        let mut guest = reply(1, &[]);
        guest.dietary = "x".repeat(MAX_TEXT_CHARS + 1);
        let submission = Submission {
            guests: vec![guest],
            stay: None,
            note: None,
        };
        assert_eq!(
            plan(&submission, &one_guest(&EVENTS)),
            Err(RsvpError::TooLong)
        );
    }

    #[test]
    fn text_is_trimmed() {
        let mut guest = reply(1, &[]);
        guest.dietary = "  nut allergy \n".into();
        let plan = plan(
            &Submission {
                guests: vec![guest],
                stay: None,
                note: None,
            },
            &one_guest(&EVENTS),
        )
        .unwrap();
        assert_eq!(plan.details[0].dietary, "nut allergy");
    }

    #[test]
    fn answers_after_the_deadline_are_rejected_unless_reopened() {
        let mut ctx = one_guest(&EVENTS);
        ctx.deadlines
            .insert("day2".into(), Some(NOW - time::Duration::days(1)));
        let submission = Submission {
            guests: vec![reply(1, &[("day2", Answer::Declined)])],
            stay: None,
            note: None,
        };

        assert_eq!(plan(&submission, &ctx), Err(RsvpError::DeadlinePassed));
        ctx.reopened = true;
        assert!(plan(&submission, &ctx).is_ok());
    }

    #[test]
    fn open_event_can_be_answered_when_another_has_closed() {
        let mut ctx = one_guest(&EVENTS);
        ctx.deadlines
            .insert("day2".into(), Some(NOW - time::Duration::days(1)));
        let submission = Submission {
            guests: vec![reply(1, &[("day1", Answer::Attending)])],
            stay: None,
            note: None,
        };
        assert!(plan(&submission, &ctx).is_ok());
    }

    const ARRIVAL: PrimitiveDateTime = datetime!(2027-06-10 14:30);

    fn with_stay(stay: Stay) -> Submission {
        Submission {
            guests: vec![],
            stay: Some(stay),
            note: None,
        }
    }

    proptest! {
        #[test]
        fn stay_is_accepted_iff_departure_is_not_before_arrival(
            offset_minutes in -20_000i64..20_000,
        ) {
            let stay = Stay {
                arrival: Some(ARRIVAL),
                departure: Some(ARRIVAL + time::Duration::minutes(offset_minutes)),
            };
            let result = plan(&with_stay(stay), &one_guest(&EVENTS));
            if offset_minutes >= 0 {
                prop_assert_eq!(result.map(|p| p.stay), Ok(Some(stay)));
            } else {
                prop_assert_eq!(result, Err(RsvpError::StayOutOfOrder));
            }
        }
    }

    #[test]
    fn stay_with_one_or_no_dates_is_accepted() {
        for stay in [
            Stay::default(),
            Stay {
                arrival: Some(ARRIVAL),
                departure: None,
            },
            Stay {
                arrival: None,
                departure: Some(ARRIVAL),
            },
        ] {
            assert_eq!(
                plan(&with_stay(stay), &one_guest(&EVENTS)).map(|p| p.stay),
                Ok(Some(stay))
            );
        }
    }

    #[test]
    fn omitted_stay_is_left_unchanged() {
        let submission = Submission {
            guests: vec![],
            stay: None,
            note: None,
        };
        assert_eq!(
            plan(&submission, &one_guest(&EVENTS)).map(|p| p.stay),
            Ok(None)
        );
    }

    #[test]
    fn stay_after_every_deadline_is_rejected_unless_reopened() {
        let mut ctx = one_guest(&EVENTS);
        for event in EVENTS {
            ctx.deadlines
                .insert(event.into(), Some(NOW - time::Duration::days(1)));
        }
        let submission = with_stay(Stay::default());

        assert_eq!(plan(&submission, &ctx), Err(RsvpError::DeadlinePassed));
        ctx.reopened = true;
        assert!(plan(&submission, &ctx).is_ok());
    }

    fn with_note(note: &str) -> Submission {
        Submission {
            guests: vec![],
            stay: None,
            note: Some(note.to_owned()),
        }
    }

    #[test]
    fn invitation_note_is_trimmed() {
        assert_eq!(
            plan(&with_note("  Gratulerer! \n"), &one_guest(&EVENTS)).map(|p| p.note),
            Ok(Some("Gratulerer!".to_owned()))
        );
    }

    #[test]
    fn overlong_invitation_note_is_rejected() {
        let note = "x".repeat(MAX_TEXT_CHARS + 1);
        assert_eq!(
            plan(&with_note(&note), &one_guest(&EVENTS)),
            Err(RsvpError::TooLong)
        );
    }

    #[test]
    fn omitted_invitation_note_is_left_unchanged() {
        let submission = Submission {
            guests: vec![],
            stay: None,
            note: None,
        };
        assert_eq!(
            plan(&submission, &one_guest(&EVENTS)).map(|p| p.note),
            Ok(None)
        );
    }

    #[test]
    fn invitation_note_after_every_deadline_is_rejected_unless_reopened() {
        let mut ctx = one_guest(&EVENTS);
        for event in EVENTS {
            ctx.deadlines
                .insert(event.into(), Some(NOW - time::Duration::days(1)));
        }

        assert_eq!(
            plan(&with_note("Hei"), &ctx),
            Err(RsvpError::DeadlinePassed)
        );
        ctx.reopened = true;
        assert!(plan(&with_note("Hei"), &ctx).is_ok());
    }

    #[test]
    fn stay_uses_local_minutes_in_json() {
        let stay: Stay =
            serde_json::from_str(r#"{ "arrival": "2027-06-10T14:30", "departure": null }"#)
                .unwrap();
        assert_eq!(stay.arrival, Some(ARRIVAL));
        assert_eq!(stay.departure, None);
        assert_eq!(
            serde_json::to_value(stay).unwrap(),
            serde_json::json!({ "arrival": "2027-06-10T14:30", "departure": null })
        );
    }
}

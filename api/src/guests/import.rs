use std::io::Read;

use serde::Deserialize;
use sqlx::PgPool;

use super::{AdminError, NewGuest, bounded, create_group_tx, insert_guest, invite_id, non_empty};
use crate::invitations::Token;

#[derive(Debug, Deserialize)]
struct Row {
    group: String,
    guest: String,
    /// Event IDs separated by `;`, e.g. `day1;day2`.
    events: String,
    #[serde(default)]
    dietary: String,
    #[serde(default)]
    note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportGroup {
    pub label: String,
    /// The group's greeting. Rows may leave it empty or repeat it.
    pub note: String,
    pub guests: Vec<NewGuest>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowError {
    /// 1-based line in the file, counting the header.
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct ImportReport {
    /// Groups created by this import, with their only copy of the token.
    pub new_groups: Vec<(String, Token)>,
    pub guests_added: usize,
    pub guests_unchanged: usize,
}

/// Parses `group,guest,events,dietary,note` CSV into groups, in file order.
/// Reports every invalid row instead of stopping at the first.
pub fn parse_csv(reader: impl Read) -> Result<Vec<ImportGroup>, Vec<RowError>> {
    let mut groups: Vec<ImportGroup> = Vec::new();
    let mut errors = Vec::new();

    for (index, record) in csv::Reader::from_reader(reader)
        .deserialize::<Row>()
        .enumerate()
    {
        let line = index + 2;
        let row = match record {
            Ok(row) => row,
            Err(err) => {
                errors.push(RowError {
                    line,
                    message: err.to_string(),
                });
                continue;
            }
        };
        match parse_row(&row) {
            Ok((label, note, guest)) => {
                let index = groups
                    .iter()
                    .position(|g| g.label == label)
                    .unwrap_or_else(|| {
                        groups.push(ImportGroup {
                            label,
                            note: String::new(),
                            guests: Vec::new(),
                        });
                        groups.len() - 1
                    });
                let group = &mut groups[index];
                if !note.is_empty() && !group.note.is_empty() && note != group.note {
                    errors.push(RowError {
                        line,
                        message: format!(
                            "the group already has a different note: {:?}",
                            group.note
                        ),
                    });
                } else if group.guests.iter().any(|g| g.name == guest.name) {
                    errors.push(RowError {
                        line,
                        message: format!("duplicate guest {:?}", guest.name),
                    });
                } else {
                    if !note.is_empty() {
                        group.note = note;
                    }
                    group.guests.push(guest);
                }
            }
            Err(err) => errors.push(RowError {
                line,
                message: err.to_string(),
            }),
        }
    }

    if errors.is_empty() {
        Ok(groups)
    } else {
        Err(errors)
    }
}

fn parse_row(row: &Row) -> Result<(String, String, NewGuest), AdminError> {
    let label = non_empty("group", &row.group)?;
    let events: Vec<String> = row
        .events
        .split(';')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(str::to_owned)
        .collect();
    if events.is_empty() {
        return Err(AdminError::Invalid(
            "events must list at least one event".into(),
        ));
    }
    Ok((
        label,
        bounded("note", &row.note)?,
        NewGuest {
            name: non_empty("guest", &row.guest)?,
            events,
            dietary: bounded("dietary", &row.dietary)?,
        },
    ))
}

/// Imports groups and guests in one transaction. Existing groups (including
/// their note) and guests are left as they are (missing event invitations are added), so importing
/// the same file twice changes nothing.
pub async fn import_csv(pool: &PgPool, groups: &[ImportGroup]) -> Result<ImportReport, AdminError> {
    let mut tx = pool.begin().await?;
    let mut report = ImportReport::default();

    for group in groups {
        let existing: Option<i64> =
            sqlx::query_scalar("SELECT id FROM invitation_group WHERE label = $1")
                .bind(&group.label)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(group_id) = existing else {
            let token = create_group_tx(&mut tx, &group.label, &group.note, &group.guests).await?;
            report.guests_added += group.guests.len();
            report.new_groups.push((group.label.clone(), token));
            continue;
        };
        for guest in &group.guests {
            let existing: Option<i64> =
                sqlx::query_scalar("SELECT id FROM guest WHERE group_id = $1 AND name = $2")
                    .bind(group_id)
                    .bind(&guest.name)
                    .fetch_optional(&mut *tx)
                    .await?;
            if let Some(guest_id) = existing {
                for event in &guest.events {
                    invite_id(&mut tx, guest_id, event).await?;
                }
                report.guests_unchanged += 1;
            } else {
                insert_guest(&mut tx, group_id, guest).await?;
                report.guests_added += 1;
            }
        }
    }

    tx.commit().await?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_grouped_by_label_in_file_order() {
        let csv = "group,guest,events,dietary,note\n\
                   Nordmann,Ola,day1;day2,,\n\
                   Smith,Jane,day1,vegetarian,\n\
                   Nordmann,Kari, day1 ,,\n";
        let groups = parse_csv(csv.as_bytes()).unwrap();

        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].label, "Nordmann");
        assert_eq!(groups[0].guests[0].events, ["day1", "day2"]);
        assert_eq!(groups[0].guests[1].events, ["day1"]);
        assert_eq!(groups[1].guests[0].dietary, "vegetarian");
    }

    #[test]
    fn every_invalid_row_is_reported_with_its_line() {
        let csv = "group,guest,events,dietary,note\n\
                   ,Ola,day1,,\n\
                   Smith,Jane,,,\n\
                   Smith,Jane,day1,,\n\
                   Smith,Jane,day2,,\n";
        let errors = parse_csv(csv.as_bytes()).unwrap_err();

        let lines: Vec<_> = errors.iter().map(|e| e.line).collect();
        assert_eq!(lines, [2, 3, 5]);
    }

    #[test]
    fn unicode_names_are_kept() {
        let csv = "group,guest,events,dietary,note\nКузнецовы,Анна Łukasz Ærø,day1,,\n";
        let groups = parse_csv(csv.as_bytes()).unwrap();
        assert_eq!(groups[0].guests[0].name, "Анна Łukasz Ærø");
    }
}

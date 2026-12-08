//! Excel export of the guest list. Sheets are built as plain data from a
//! snapshot ([`guest_sheets`], [`dietary_sheets`]) and written by [`write`].

use std::path::Path;

use rust_xlsxwriter::{Format, Workbook, XlsxError};

use crate::reports::{GuestLine, local_time_text, summarize};
use crate::rsvp::Attendance;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Text(String),
    Number(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub name: String,
    pub header: Vec<&'static str>,
    pub rows: Vec<Vec<Cell>>,
}

fn text(s: &str) -> Cell {
    Cell::Text(s.to_owned())
}

fn number(n: usize) -> Cell {
    Cell::Number(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Human title for an event; also used as its sheet name.
#[must_use]
pub fn event_title(event: &str) -> String {
    match event {
        "day1" => "Day 1".to_owned(),
        "day2" => "Day 2 – Zakopane".to_owned(),
        other => other.to_owned(),
    }
}

fn status_text(status: Option<Attendance>) -> &'static str {
    status.map_or("not invited", Attendance::as_str)
}

/// Guests, one sheet of confirmed attendees per event, and Summary.
#[must_use]
pub fn guest_sheets(guests: &[GuestLine], events: &[String]) -> Vec<Sheet> {
    let mut header = vec!["Group", "Name"];
    header.extend(events.iter().map(|e| match e.as_str() {
        "day1" => "Day 1",
        "day2" => "Day 2",
        _ => "Event",
    }));
    header.extend(["Arrival", "Departure", "Dietary requirements", "Note"]);

    let all = Sheet {
        name: "Guests".into(),
        header,
        rows: guests
            .iter()
            .map(|g| {
                let mut row = vec![text(&g.group), text(&g.name)];
                row.extend(events.iter().map(|e| text(status_text(g.status(e)))));
                row.extend([
                    Cell::Text(local_time_text(g.stay.arrival)),
                    Cell::Text(local_time_text(g.stay.departure)),
                    text(&g.dietary),
                    text(&g.note),
                ]);
                row
            })
            .collect(),
    };

    let per_event = events.iter().map(|event| Sheet {
        name: event_title(event),
        header: vec!["Name", "Group", "Dietary requirements", "Note"],
        rows: guests
            .iter()
            .filter(|g| g.status(event) == Some(Attendance::Attending))
            .map(|g| {
                vec![
                    text(&g.name),
                    text(&g.group),
                    text(&g.dietary),
                    text(&g.note),
                ]
            })
            .collect(),
    });

    let summary = Sheet {
        name: "Summary".into(),
        header: vec![
            "Event",
            "Attending",
            "Declined",
            "Pending",
            "Invited",
            "Not invited",
        ],
        rows: summarize(guests, events)
            .iter()
            .map(|(event, c)| {
                vec![
                    Cell::Text(event_title(event)),
                    number(c.attending),
                    number(c.declined),
                    number(c.pending),
                    number(c.invited()),
                    number(c.not_invited),
                ]
            })
            .collect(),
    };

    std::iter::once(all)
        .chain(per_event)
        .chain([summary])
        .collect()
}

/// A minimal sheet for the venue: attending guests with dietary needs only.
#[must_use]
pub fn dietary_sheets(guests: &[GuestLine], events: &[String]) -> Vec<Sheet> {
    let rows = guests
        .iter()
        .filter(|g| !g.dietary.is_empty())
        .filter_map(|g| {
            let attending: Vec<String> = events
                .iter()
                .filter(|e| g.status(e) == Some(Attendance::Attending))
                .map(|e| event_title(e))
                .collect();
            (!attending.is_empty()).then(|| {
                vec![
                    text(&g.name),
                    Cell::Text(attending.join(", ")),
                    text(&g.dietary),
                ]
            })
        })
        .collect();
    vec![Sheet {
        name: "Dietary".into(),
        header: vec!["Name", "Attending", "Dietary requirements"],
        rows,
    }]
}

/// Writes sheets to `path`. All user text is written as string cells, so
/// values like `=HYPERLINK(...)` are never evaluated as formulas.
pub fn write(sheets: &[Sheet], path: &Path) -> Result<(), XlsxError> {
    let mut workbook = Workbook::new();
    let bold = Format::new().set_bold();

    for sheet in sheets {
        let worksheet = workbook.add_worksheet();
        worksheet.set_name(&sheet.name)?;
        for (col, title) in (0u16..).zip(&sheet.header) {
            worksheet.write_string_with_format(0, col, *title, &bold)?;
        }
        for (row, cells) in (1u32..).zip(&sheet.rows) {
            for (col, cell) in (0u16..).zip(cells) {
                match cell {
                    Cell::Text(s) => worksheet.write_string(row, col, s)?,
                    Cell::Number(n) => worksheet.write_number(row, col, *n)?,
                };
            }
        }
        worksheet.set_freeze_panes(1, 0)?;
        worksheet.autofit();
    }
    workbook.save(path)
}

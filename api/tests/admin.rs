#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use calamine::{Data, Reader, Xlsx, open_workbook};
use sqlx::PgPool;
use time::OffsetDateTime;
use wedding::{
    exports,
    guests::{self, AdminError, NewGuest},
    reports,
    rsvp::Attendance,
};

const CSV: &str = "group,guest,events,dietary,note\n\
                   Nordmann,Ola,day1;day2,Nut allergy,\n\
                   Nordmann,Kari,day1;day2,,\n\
                   Кузнецовы,Анна,day1,Вегетарианка,\n\
                   Kowalski,Łukasz Żółć,day2,\"=HYPERLINK(\"\"http://evil.test\"\")\",+1 note\n";

fn events() -> Vec<String> {
    vec!["day1".into(), "day2".into()]
}

async fn import(pool: &PgPool, csv: &str) -> Result<guests::ImportReport, AdminError> {
    guests::import_csv(pool, &guests::parse_csv(csv.as_bytes()).unwrap()).await
}

fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("wedding-{}-{name}.xlsx", std::process::id()))
}

#[sqlx::test]
async fn importing_the_same_file_twice_changes_nothing(pool: PgPool) {
    let first = import(&pool, CSV).await.unwrap();
    let before = reports::guest_lines(&pool).await.unwrap();
    let second = import(&pool, CSV).await.unwrap();

    assert_eq!(first.new_groups.len(), 3);
    assert_eq!(first.guests_added, 4);
    assert_eq!(second.new_groups.len(), 0);
    assert_eq!(second.guests_added, 0);
    assert_eq!(second.guests_unchanged, 4);
    assert_eq!(reports::guest_lines(&pool).await.unwrap(), before);
}

#[sqlx::test]
async fn an_import_with_an_unknown_event_writes_nothing(pool: PgPool) {
    let csv = "group,guest,events,dietary,note\nA,Ola,day1,,\nB,Kari,day9,,\n";
    let err = import(&pool, csv).await.unwrap_err();

    assert!(matches!(err, AdminError::EventNotFound(e) if e == "day9"));
    assert_eq!(guests::list_groups(&pool).await.unwrap(), []);
}

#[sqlx::test]
async fn pending_declined_and_not_invited_are_counted_separately(pool: PgPool) {
    guests::create_group(
        &pool,
        "G",
        &[
            NewGuest::named("A", &["day1", "day2"]),
            NewGuest::named("B", &["day1"]),
            NewGuest::named("C", &["day1"]),
        ],
    )
    .await
    .unwrap();
    let now = OffsetDateTime::now_utc();
    guests::set_attendance(&pool, "G", "A", "day1", Attendance::Attending, now)
        .await
        .unwrap();
    guests::set_attendance(&pool, "G", "B", "day1", Attendance::Declined, now)
        .await
        .unwrap();

    let summary = reports::summarize(&reports::guest_lines(&pool).await.unwrap(), &events());

    let day1 = summary["day1"];
    assert_eq!(
        (
            day1.attending,
            day1.declined,
            day1.pending,
            day1.not_invited
        ),
        (1, 1, 1, 0)
    );
    let day2 = summary["day2"];
    assert_eq!(
        (
            day2.attending,
            day2.declined,
            day2.pending,
            day2.not_invited
        ),
        (0, 0, 1, 2)
    );
}

#[sqlx::test]
async fn admin_cannot_set_an_answer_for_an_uninvited_event(pool: PgPool) {
    guests::create_group(&pool, "G", &[NewGuest::named("A", &["day1"])])
        .await
        .unwrap();
    let err = guests::set_attendance(
        &pool,
        "G",
        "A",
        "day2",
        Attendance::Attending,
        OffsetDateTime::now_utc(),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, AdminError::Invalid(_)));
}

#[sqlx::test]
async fn workbook_matches_the_summary_and_keeps_text_as_text(pool: PgPool) {
    let report = import(&pool, CSV).await.unwrap();
    let now = OffsetDateTime::now_utc();
    guests::set_attendance(&pool, "Nordmann", "Ola", "day1", Attendance::Attending, now)
        .await
        .unwrap();
    guests::set_attendance(
        &pool,
        "Kowalski",
        "Łukasz Żółć",
        "day2",
        Attendance::Attending,
        now,
    )
    .await
    .unwrap();
    guests::set_attendance(
        &pool,
        "Кузнецовы",
        "Анна",
        "day1",
        Attendance::Declined,
        now,
    )
    .await
    .unwrap();

    let lines = reports::guest_lines(&pool).await.unwrap();
    let path = temp_path("guests");
    exports::write(&exports::guest_sheets(&lines, &events()), &path).unwrap();
    let mut book: Xlsx<_> = open_workbook(&path).unwrap();
    std::fs::remove_file(&path).unwrap();

    assert_eq!(
        book.sheet_names(),
        ["Guests", "Day 1", "Day 2 – Zakopane", "Summary"]
    );

    let guests_sheet = book.worksheet_range("Guests").unwrap();
    let cells: Vec<&Data> = guests_sheet.cells().map(|(_, _, c)| c).collect();
    assert!(cells.contains(&&Data::String("Анна".into())));
    assert!(cells.contains(&&Data::String("Łukasz Żółć".into())));
    assert!(cells.contains(&&Data::String("=HYPERLINK(\"http://evil.test\")".into())));
    assert!(cells.contains(&&Data::String("+1 note".into())));
    let formulas = book.worksheet_formula("Guests").unwrap();
    assert!(
        formulas.cells().all(|(_, _, f)| f.is_empty()),
        "no cell may be a formula"
    );

    let all_text: String = cells.iter().map(ToString::to_string).collect();
    for (_, token) in &report.new_groups {
        assert!(
            !all_text.contains(&token.encode()),
            "tokens must not be exported"
        );
    }

    let summary = reports::summarize(&lines, &events());
    let sheet = book.worksheet_range("Summary").unwrap();
    for (row, (event, counts)) in sheet.rows().skip(1).zip(&summary) {
        assert_eq!(row[0], Data::String(exports::event_title(event)));
        let numbers: Vec<_> = row[1..]
            .iter()
            .map(|d| match d {
                Data::Float(f) => *f as usize,
                Data::Int(i) => *i as usize,
                other => panic!("not a number: {other:?}"),
            })
            .collect();
        assert_eq!(
            numbers,
            [
                counts.attending,
                counts.declined,
                counts.pending,
                counts.invited(),
                counts.not_invited
            ]
        );
    }

    let day1 = book.worksheet_range("Day 1").unwrap();
    assert_eq!(day1.height() - 1, summary["day1"].attending);
}

#[sqlx::test]
async fn dietary_export_lists_only_attending_guests_with_needs(pool: PgPool) {
    import(&pool, CSV).await.unwrap();
    let now = OffsetDateTime::now_utc();
    guests::set_attendance(&pool, "Nordmann", "Ola", "day1", Attendance::Attending, now)
        .await
        .unwrap();
    guests::set_attendance(
        &pool,
        "Кузнецовы",
        "Анна",
        "day1",
        Attendance::Declined,
        now,
    )
    .await
    .unwrap();

    let sheets = exports::dietary_sheets(&reports::guest_lines(&pool).await.unwrap(), &events());

    assert_eq!(
        sheets[0].header,
        ["Name", "Attending", "Dietary requirements"]
    );
    assert_eq!(
        sheets[0].rows,
        [vec![
            exports::Cell::Text("Ola".into()),
            exports::Cell::Text("Day 1".into()),
            exports::Cell::Text("Nut allergy".into()),
        ]]
    );
}

#[sqlx::test]
async fn guest_list_shows_the_group_arrival_and_departure(pool: PgPool) {
    import(&pool, CSV).await.unwrap();
    sqlx::query(
        "UPDATE invitation_group SET arrival = '2027-06-10 14:30', departure = NULL
         WHERE label = 'Nordmann'",
    )
    .execute(&pool)
    .await
    .unwrap();

    let sheets = exports::guest_sheets(&reports::guest_lines(&pool).await.unwrap(), &events());

    let guests = &sheets[0];
    let column = |title: &str| guests.header.iter().position(|h| *h == title).unwrap();
    let (arrival, departure) = (column("Arrival"), column("Departure"));
    let nordmann: Vec<_> = guests
        .rows
        .iter()
        .filter(|row| row[0] == exports::Cell::Text("Nordmann".into()))
        .collect();
    assert_eq!(
        nordmann.len(),
        2,
        "every guest in the group shows the dates"
    );
    for row in nordmann {
        assert_eq!(row[arrival], exports::Cell::Text("2027-06-10 14:30".into()));
        assert_eq!(row[departure], exports::Cell::Text(String::new()));
    }
}

#[sqlx::test]
async fn the_note_is_shared_by_everyone_in_the_group(pool: PgPool) {
    let csv = "group,guest,events,dietary,note\n\
               Nordmann,Ola,day1,,Ser frem til det\n\
               Nordmann,Kari,day1,,\n\
               Smith,Jane,day1,,\n";
    import(&pool, csv).await.unwrap();

    let notes = |lines: Vec<reports::GuestLine>| -> Vec<(String, String)> {
        lines.into_iter().map(|g| (g.name, g.note)).collect()
    };
    assert_eq!(
        notes(reports::guest_lines(&pool).await.unwrap()),
        [
            ("Kari".into(), "Ser frem til det".into()),
            ("Ola".into(), "Ser frem til det".into()),
            ("Jane".into(), String::new()),
        ]
    );

    guests::set_note(&pool, "Smith", "  See you there ")
        .await
        .unwrap();
    let lines = reports::guest_lines(&pool).await.unwrap();
    assert_eq!(lines[2].note, "See you there");
    assert!(matches!(
        guests::set_note(&pool, "Nobody", "x").await,
        Err(AdminError::GroupNotFound(_))
    ));
}

#[test]
fn different_notes_within_one_group_are_rejected() {
    let csv = "group,guest,events,dietary,note\n\
               Nordmann,Ola,day1,,Hei\n\
               Nordmann,Kari,day1,,Hallo\n";
    let errors = guests::parse_csv(csv.as_bytes()).unwrap_err();
    assert_eq!(errors.iter().map(|e| e.line).collect::<Vec<_>>(), [3]);
}

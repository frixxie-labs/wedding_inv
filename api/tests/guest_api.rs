use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use wedding::{
    guests::{self, NewGuest},
    http::{RateLimit, router},
};

fn app(pool: PgPool) -> Router {
    router(pool, RateLimit::default())
}

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-forwarded-for", "203.0.113.7")
        .header("content-type", "application/json");
    let request = match body {
        Some(body) => request.body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn household(pool: &PgPool) -> String {
    guests::create_group(
        pool,
        "Nordmann",
        &[
            NewGuest::named("Ola", &["day1", "day2"]),
            NewGuest::named("Kari", &["day1", "day2"]),
            NewGuest::named("Per", &["day1"]),
        ],
    )
    .await
    .unwrap()
    .encode()
}

fn guest_id(invitation: &Value, name: &str) -> i64 {
    invitation["guests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["name"] == name)
        .unwrap()["id"]
        .as_i64()
        .unwrap()
}

fn status(invitation: &Value, name: &str, event: &str) -> String {
    let guest = invitation["guests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["name"] == name)
        .unwrap();
    guest["responses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["event_id"] == event)
        .map_or("not invited".into(), |r| {
            r["attendance"].as_str().unwrap().into()
        })
}

// --- F03: private links -----------------------------------------------------

#[sqlx::test]
async fn a_token_returns_only_its_own_group(pool: PgPool) {
    let token = household(&pool).await;
    guests::create_group(&pool, "Smith", &[NewGuest::named("Jane", &["day1"])])
        .await
        .unwrap();
    let app = app(pool);

    let (code, body) = send(&app, "GET", &format!("/api/invitations/{token}"), None).await;

    assert_eq!(code, StatusCode::OK);
    let names: Vec<_> = body["guests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["name"].clone())
        .collect();
    assert_eq!(names, ["Ola", "Kari", "Per"]);
    assert_eq!(status(&body, "Per", "day2"), "not invited");
    assert_eq!(status(&body, "Ola", "day2"), "pending");
    assert!(
        body.get("label").is_none(),
        "internal label must not be exposed"
    );
    let events: Vec<_> = body["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].clone())
        .collect();
    assert_eq!(events, ["day1", "day2"]);
    assert_eq!(body["events"][0]["starts_on"], "2027-06-11");
}

#[sqlx::test]
async fn unknown_malformed_and_revoked_tokens_fail_identically(pool: PgPool) {
    let token = household(&pool).await;
    guests::revoke_link(&pool, "Nordmann").await.unwrap();
    let app = app(pool);

    let unknown = wedding::invitations::Token::generate().encode();
    for t in [token.as_str(), unknown.as_str(), "short", "not%2Ba-token"] {
        let (code, body) = send(&app, "GET", &format!("/api/invitations/{t}"), None).await;
        assert_eq!(code, StatusCode::NOT_FOUND, "{t}");
        assert_eq!(body, json!({ "error": "not_found" }));
    }
}

#[sqlx::test]
async fn rotating_a_link_invalidates_the_old_one(pool: PgPool) {
    let old = household(&pool).await;
    let new = guests::rotate_link(&pool, "Nordmann")
        .await
        .unwrap()
        .encode();
    let app = app(pool);

    let (old_code, _) = send(&app, "GET", &format!("/api/invitations/{old}"), None).await;
    let (new_code, _) = send(&app, "GET", &format!("/api/invitations/{new}"), None).await;
    assert_eq!(old_code, StatusCode::NOT_FOUND);
    assert_eq!(new_code, StatusCode::OK);
}

#[sqlx::test]
async fn token_endpoints_are_rate_limited(pool: PgPool) {
    let app = router(
        pool,
        RateLimit {
            replenish_every_ms: 60_000,
            burst: 3,
        },
    );
    let uri = format!(
        "/api/invitations/{}",
        wedding::invitations::Token::generate().encode()
    );

    let mut codes = Vec::new();
    for _ in 0..4 {
        codes.push(send(&app, "GET", &uri, None).await.0);
    }
    assert_eq!(codes[..3], [StatusCode::NOT_FOUND; 3]);
    assert_eq!(codes[3], StatusCode::TOO_MANY_REQUESTS);
}

// --- F04: RSVP ---------------------------------------------------------------

#[sqlx::test]
async fn mixed_household_answers_are_saved_independently(pool: PgPool) {
    let token = household(&pool).await;
    let app = app(pool);
    let uri = format!("/api/invitations/{token}");
    let (_, invitation) = send(&app, "GET", &uri, None).await;
    let (ola, kari) = (guest_id(&invitation, "Ola"), guest_id(&invitation, "Kari"));

    let submission = json!({ "guests": [
        { "guest_id": ola, "dietary": "Nut allergy", "responses": [
            { "event_id": "day1", "attendance": "attending" },
            { "event_id": "day2", "attendance": "declined" } ] },
        { "guest_id": kari, "responses": [
            { "event_id": "day1", "attendance": "attending" } ] },
    ]});
    let (code, saved) = send(&app, "PUT", &format!("{uri}/rsvp"), Some(submission)).await;
    assert_eq!(code, StatusCode::OK);

    let (_, reloaded) = send(&app, "GET", &uri, None).await;
    assert_eq!(saved, reloaded);
    assert_eq!(status(&reloaded, "Ola", "day1"), "attending");
    assert_eq!(status(&reloaded, "Ola", "day2"), "declined");
    assert_eq!(status(&reloaded, "Kari", "day1"), "attending");
    assert_eq!(status(&reloaded, "Kari", "day2"), "pending");
    assert_eq!(status(&reloaded, "Per", "day1"), "pending");
}

#[sqlx::test]
async fn resubmitting_updates_answers_in_place(pool: PgPool) {
    let token = household(&pool).await;
    let app = app(pool.clone());
    let uri = format!("/api/invitations/{token}");
    let (_, invitation) = send(&app, "GET", &uri, None).await;
    let per = guest_id(&invitation, "Per");

    for answer in ["attending", "declined", "declined"] {
        let body = json!({ "guests": [{ "guest_id": per, "responses": [{ "event_id": "day1", "attendance": answer }] }] });
        assert_eq!(
            send(&app, "PUT", &format!("{uri}/rsvp"), Some(body))
                .await
                .0,
            StatusCode::OK
        );
    }

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM event_invitation WHERE guest_id = $1")
        .bind(per)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
    let (_, reloaded) = send(&app, "GET", &uri, None).await;
    assert_eq!(status(&reloaded, "Per", "day1"), "declined");
}

#[sqlx::test]
async fn answers_outside_the_group_are_rejected_without_writing(pool: PgPool) {
    let token = household(&pool).await;
    guests::create_group(&pool, "Smith", &[NewGuest::named("Jane", &["day1"])])
        .await
        .unwrap();
    let jane: i64 = sqlx::query_scalar("SELECT id FROM guest WHERE name = 'Jane'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let app = app(pool);
    let uri = format!("/api/invitations/{token}");
    let (_, invitation) = send(&app, "GET", &uri, None).await;
    let (ola, per) = (guest_id(&invitation, "Ola"), guest_id(&invitation, "Per"));

    let valid = json!({ "guest_id": ola, "responses": [{ "event_id": "day1", "attendance": "attending" }] });
    for (bad, code) in [
        (json!({ "guest_id": jane, "responses": [] }), "not_invited"),
        (
            json!({ "guest_id": per, "responses": [{ "event_id": "day2", "attendance": "attending" }] }),
            "not_invited",
        ),
        (
            json!({ "guest_id": per, "responses": [{ "event_id": "day1", "attendance": "pending" }] }),
            "invalid",
        ),
    ] {
        let body = json!({ "guests": [valid.clone(), bad] });
        let (status_code, error) = send(&app, "PUT", &format!("{uri}/rsvp"), Some(body)).await;
        assert_eq!(status_code, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error, json!({ "error": code }));
    }

    let (_, reloaded) = send(&app, "GET", &uri, None).await;
    assert_eq!(
        status(&reloaded, "Ola", "day1"),
        "pending",
        "valid part must not be written"
    );
}

#[sqlx::test]
async fn deadline_closes_answers_until_reopened(pool: PgPool) {
    let token = household(&pool).await;
    let app = app(pool.clone());
    let uri = format!("/api/invitations/{token}");
    let (_, invitation) = send(&app, "GET", &uri, None).await;
    assert_eq!(
        invitation["events"][0]["open"], true,
        "no deadline means open"
    );
    let body = json!({ "guests": [{ "guest_id": guest_id(&invitation, "Ola"),
        "responses": [{ "event_id": "day1", "attendance": "attending" }] }] });

    let past = time::OffsetDateTime::now_utc() - time::Duration::days(1);
    wedding::events::set_deadline(&pool, "day1", Some(past))
        .await
        .unwrap();
    let (code, error) = send(&app, "PUT", &format!("{uri}/rsvp"), Some(body.clone())).await;
    assert_eq!(code, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error, json!({ "error": "deadline_passed" }));

    guests::set_reopened(&pool, "Nordmann", true).await.unwrap();
    assert_eq!(
        send(&app, "PUT", &format!("{uri}/rsvp"), Some(body))
            .await
            .0,
        StatusCode::OK
    );
}

// --- F09: arrival and departure ----------------------------------------------

#[sqlx::test]
async fn stay_is_saved_kept_when_omitted_and_can_be_cleared(pool: PgPool) {
    let token = household(&pool).await;
    let app = app(pool);
    let uri = format!("/api/invitations/{token}");
    let rsvp = format!("{uri}/rsvp");

    let (_, initial) = send(&app, "GET", &uri, None).await;
    assert_eq!(
        initial["stay"],
        json!({ "arrival": null, "departure": null })
    );

    let stay = json!({ "arrival": "2027-06-10T14:30", "departure": "2027-06-13T09:15" });
    let (code, saved) = send(
        &app,
        "PUT",
        &rsvp,
        Some(json!({ "guests": [], "stay": stay })),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(saved["stay"], stay);

    let (_, kept) = send(&app, "PUT", &rsvp, Some(json!({ "guests": [] }))).await;
    assert_eq!(kept["stay"], stay, "omitting stay leaves it unchanged");

    let cleared = json!({ "arrival": null, "departure": null });
    let (_, reloaded) = send(
        &app,
        "PUT",
        &rsvp,
        Some(json!({ "guests": [], "stay": cleared })),
    )
    .await;
    assert_eq!(reloaded["stay"], cleared);
}

#[sqlx::test]
async fn departure_before_arrival_is_rejected_without_writing(pool: PgPool) {
    let token = household(&pool).await;
    let app = app(pool);
    let uri = format!("/api/invitations/{token}");
    let (_, invitation) = send(&app, "GET", &uri, None).await;

    let body = json!({
        "guests": [{ "guest_id": guest_id(&invitation, "Ola"),
            "responses": [{ "event_id": "day1", "attendance": "attending" }] }],
        "stay": { "arrival": "2027-06-13T10:00", "departure": "2027-06-10T10:00" },
    });
    let (code, error) = send(&app, "PUT", &format!("{uri}/rsvp"), Some(body)).await;
    assert_eq!(code, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error, json!({ "error": "invalid" }));

    let (_, reloaded) = send(&app, "GET", &uri, None).await;
    assert_eq!(status(&reloaded, "Ola", "day1"), "pending");
    assert_eq!(reloaded["stay"]["arrival"], Value::Null);
}

#[sqlx::test]
async fn the_greeting_belongs_to_the_invitation(pool: PgPool) {
    let token = household(&pool).await;
    let app = app(pool);
    let uri = format!("/api/invitations/{token}");
    let (_, initial) = send(&app, "GET", &uri, None).await;
    assert_eq!(initial["note"], "");
    assert!(
        initial["guests"][0].get("note").is_none(),
        "guests no longer have their own note"
    );

    let (code, saved) = send(
        &app,
        "PUT",
        &format!("{uri}/rsvp"),
        Some(json!({ "guests": [], "note": " Gratulerer! " })),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(saved["note"], "Gratulerer!");

    let ola = guest_id(&initial, "Ola");
    let per_guest = json!({ "guests": [{ "guest_id": ola, "note": "old shape" }] });
    let (code, _) = send(&app, "PUT", &format!("{uri}/rsvp"), Some(per_guest)).await;
    assert_eq!(code, StatusCode::UNPROCESSABLE_ENTITY);
}

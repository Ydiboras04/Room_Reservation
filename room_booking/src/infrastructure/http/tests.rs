//! Tests de l'API de bout en bout : requête HTTP → router → use case → dépôts en mémoire.
//! Le router est appelé directement (`oneshot`), sans ouvrir de port réseau.

use std::sync::Arc;

use axum::{
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chrono::NaiveDateTime;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use utoipa::OpenApi;

use crate::{
    application::{
        fakes::{
            FailingRepository, FakeHasher, FakeNotifier, FixedClock, InMemoryBookingRepository,
            InMemoryCredentialRepository, InMemoryRoomRepository, InMemoryUserRepository, Notification,
        },
        ports::Credentials,
    },
    domain::{
        booking::{
            Booking, BookingStatus,
            tests::{amphi, booking, event_date, requested_at, salle_101, t},
        },
        user::{User, UserRole},
    },
    infrastructure::{
        http::{ApiDoc, DOCS_PATH, SPEC_PATH, TOKEN_TTL, TokenService, cors_layer, parse_origins, router},
        state::{Adapters, AppState, Auth},
    },
};

struct TestAdapters;

impl Adapters for TestAdapters {
    type Users = InMemoryUserRepository;
    type Rooms = InMemoryRoomRepository;
    type Bookings = InMemoryBookingRepository;
    type Credentials = InMemoryCredentialRepository;
    type Notifier = FakeNotifier;
    type Clock = FixedClock;
    type Hasher = FakeHasher;
}

/// Comme `TestAdapters`, mais le stockage des réservations est en panne.
struct BrokenStorage;

impl Adapters for BrokenStorage {
    type Users = InMemoryUserRepository;
    type Rooms = InMemoryRoomRepository;
    type Bookings = FailingRepository;
    type Credentials = InMemoryCredentialRepository;
    type Notifier = FakeNotifier;
    type Clock = FixedClock;
    type Hasher = FakeHasher;
}

fn users() -> InMemoryUserRepository {
    InMemoryUserRepository::with(vec![
        User::new("A-001".into(), "User1".into(), UserRole::Applicant),
        User::new("A-002".into(), "User2".into(), UserRole::Applicant),
        User::new("RESP-001".into(), "Chef".into(), UserRole::Responsible),
    ])
}

const SECRET: &[u8] = b"secret des tests HTTP, au moins 32 octets";

/// Alice (A-001) se connecte avec `alice@example.com` / `secret` ; le responsable avec
/// `chef@example.com` / `secret`. A-002 n'a pas d'identifiants.
fn auth<A: Adapters<Credentials = InMemoryCredentialRepository, Hasher = FakeHasher>>() -> Auth<A> {
    let account = |user_id: &str, email: &str| Credentials {
        user_id: user_id.into(),
        email: email.into(),
        password_hash: FakeHasher::hash("secret"),
    };
    Auth {
        credentials: InMemoryCredentialRepository::with(vec![
            account("A-001", "alice@example.com"),
            account("RESP-001", "chef@example.com"),
        ]),
        hasher: FakeHasher::default(),
        tokens: TokenService::new(SECRET, TOKEN_TTL).unwrap(),
    }
}

fn rooms() -> InMemoryRoomRepository {
    InMemoryRoomRepository::with(vec![salle_101(), amphi()])
}

/// État de test avec l'horloge figée à `now` et des réservations déjà enregistrées.
fn app_at(now: NaiveDateTime, bookings: Vec<Booking>) -> Arc<AppState<TestAdapters>> {
    Arc::new(AppState::new(
        users(),
        rooms(),
        InMemoryBookingRepository::with(bookings),
        FakeNotifier::default(),
        FixedClock(now),
        auth(),
    ))
}

/// Au moment de la demande (6 jours avant l'événement, R4 respectée), aucune réservation.
fn app() -> Arc<AppState<TestAdapters>> {
    app_at(requested_at(), vec![])
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    json: Value,
}

async fn call<A: Adapters>(
    state: &Arc<AppState<A>>,
    method: Method,
    uri: &str,
    user: Option<&str>,
    body: Option<String>,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri);
    // L'utilisateur est authentifié par un jeton émis pour son id (comme après `/auth/login`).
    if let Some(user) = user {
        request = request.header(header::AUTHORIZATION, bearer(state, user));
    }
    let request = match body {
        Some(body) => request.header(header::CONTENT_TYPE, "application/json").body(Body::from(body)),
        None => request.body(Body::empty()),
    }
    .unwrap();

    let response = router(state.clone()).oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap() };
    Reply { status, headers, json }
}

fn bearer<A: Adapters>(state: &Arc<AppState<A>>, user_id: &str) -> String {
    format!("Bearer {}", state.auth.tokens.issue(user_id).token)
}

/// Requête avec un en-tête Authorization choisi par le test (jeton absent, faux…).
async fn call_with_authorization(uri: &str, authorization: &str) -> Reply {
    let request = Request::builder().uri(uri).header(header::AUTHORIZATION, authorization).body(Body::empty()).unwrap();
    let response = router(app()).oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Reply { status, headers, json: serde_json::from_slice(&bytes).unwrap() }
}

/// Demande de salle(s) le jour de l'événement de test, faite par `user`.
async fn submit<A: Adapters>(state: &Arc<AppState<A>>, user: &str, rooms: &[&str], participants: u8, start: &str, end: &str) -> Reply {
    let body = json!({
        "room_ids": rooms,
        "participants": participants,
        "event_date": event_date(),
        "event_start": start,
        "event_end": end,
        "reason": "Réunion d'équipe",
    });
    call(state, Method::POST, "/bookings", Some(user), Some(body.to_string())).await
}

/// Réservation B-001 de A-001, approuvée (salles bloquées), 10h–12h en salle 101.
fn approved_booking() -> Booking {
    let mut b = booking("B-001", salle_101(), BookingStatus::Requested, t(10, 0), t(12, 0));
    b.approve();
    b
}

// ---------- catalogue ----------

#[tokio::test]
async fn rooms_are_listed_without_authentication() {
    let reply = call(&app(), Method::GET, "/rooms", None, None).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json,
        json!([
            { "id": "R-101", "name": "Salle 101", "capacity": 30, "kind": "standard" },
            { "id": "R-001", "name": "Amphi A", "capacity": 100, "kind": "amphi" },
        ])
    );
}

// ---------- soumission ----------

#[tokio::test]
async fn standard_room_booking_is_created_and_confirmed() {
    let state = app();

    let reply = submit(&state, "A-001", &["R-101"], 20, "10:00", "11:00").await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json["outcome"], "confirmed");
    let booking = &reply.json["booking"];
    assert_eq!(booking["status"], "approved");
    assert_eq!(booking["applicant_id"], "A-001");
    assert_eq!(booking["room_ids"], json!(["R-101"]));
    assert_eq!(booking["reason"], "Réunion d'équipe");
    assert_eq!(booking["event_start"], "10:00:00");
    let id = booking["id"].as_str().unwrap();
    assert_eq!(reply.headers[header::LOCATION], format!("/bookings/{id}"));
    assert_eq!(state.notifier.sent(), vec![Notification::Confirmed(id.into())]);
}

#[tokio::test]
async fn amphi_booking_is_created_pending_approval() {
    let reply = submit(&app(), "A-001", &["R-001"], 80, "14:00", "16:00").await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json["outcome"], "pending_approval");
    assert_eq!(reply.json["booking"]["status"], "requested");
}

#[tokio::test]
async fn missing_token_is_401() {
    let body = json!({ "room_ids": ["R-101"], "participants": 20, "event_date": event_date(), "event_start": "10:00", "event_end": "11:00", "reason": "Réunion" });

    let reply = call(&app(), Method::POST, "/bookings", None, Some(body.to_string())).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.json["error"], "missing_token");
}

#[tokio::test]
async fn invalid_or_foreign_token_is_401() {
    let foreign = TokenService::new(b"secret d'un autre serveur, 32 octets ou +", TOKEN_TTL).unwrap();
    let cases = [
        "Bearer pas-un-jeton".to_string(),
        format!("Bearer {}", foreign.issue("A-001").token),
        // Ancien schéma : l'id en clair n'est plus accepté.
        "A-001".to_string(),
    ];
    for authorization in cases {
        let reply = call_with_authorization("/bookings/mine", &authorization).await;

        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{authorization}");
        let expected = if authorization.starts_with("Bearer ") { "invalid_token" } else { "missing_token" };
        assert_eq!(reply.json["error"], expected, "{authorization}");
    }
}

#[tokio::test]
/// Jeton authentique mais compte supprimé depuis son émission.
async fn token_of_a_deleted_user_is_401() {
    let reply = submit(&app(), "U-404", &["R-101"], 20, "10:00", "11:00").await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.json["error"], "unknown_user");
}

#[tokio::test]
async fn taken_slot_is_409_with_alternative_slots() {
    let state = app();
    submit(&state, "A-001", &["R-101"], 20, "10:00", "11:00").await;

    let reply = submit(&state, "A-002", &["R-101"], 20, "10:00", "11:00").await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.json["error"], "slot_unavailable");
    let alternatives = reply.json["alternatives"].as_array().unwrap();
    assert!(!alternatives.is_empty());
    assert!(alternatives.contains(&json!({ "start": "11:00:00", "end": "12:00:00" })));
}

#[tokio::test]
async fn capacity_exceeded_is_422() {
    let reply = submit(&app(), "A-001", &["R-101"], 40, "10:00", "11:00").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "capacity_exceeded");
}

#[tokio::test]
async fn unknown_room_is_422() {
    let reply = submit(&app(), "A-001", &["R-999"], 20, "10:00", "11:00").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "room_not_found");
}

#[tokio::test]
async fn incomplete_body_is_422_in_api_error_format() {
    let reply = call(&app(), Method::POST, "/bookings", Some("A-001"), Some(r#"{"room_ids":["R-101"]}"#.into())).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "invalid_body");
}

#[tokio::test]
async fn blank_reason_is_422() {
    let body = json!({ "room_ids": ["R-101"], "participants": 20, "event_date": event_date(), "event_start": "10:00", "event_end": "11:00", "reason": "  " });

    let reply = call(&app(), Method::POST, "/bookings", Some("A-001"), Some(body.to_string())).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "invalid_reason");
}

#[tokio::test]
async fn unknown_field_is_rejected() {
    // Empêche par exemple d'envoyer une capacité ou un statut : ils viennent du serveur.
    let body = json!({ "room_ids": ["R-101"], "participants": 20, "event_date": event_date(), "event_start": "10:00", "event_end": "11:00", "reason": "Réunion", "status": "approved" });

    let reply = call(&app(), Method::POST, "/bookings", Some("A-001"), Some(body.to_string())).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "invalid_body");
}

#[tokio::test]
async fn malformed_json_is_400() {
    let reply = call(&app(), Method::POST, "/bookings", Some("A-001"), Some("{".into())).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json["error"], "invalid_body");
}

// ---------- validation par le responsable ----------

#[tokio::test]
async fn amphi_request_goes_through_validation() {
    let state = app();
    let created = submit(&state, "A-001", &["R-001"], 80, "14:00", "16:00").await;
    let id = created.json["booking"]["id"].as_str().unwrap().to_string();
    let validate = format!("/bookings/{id}/validate");

    let by_applicant = call(&state, Method::POST, &validate, Some("A-001"), None).await;
    assert_eq!(by_applicant.status, StatusCode::FORBIDDEN);
    assert_eq!(by_applicant.json["error"], "missing_role");

    let by_responsible = call(&state, Method::POST, &validate, Some("RESP-001"), None).await;
    assert_eq!(by_responsible.status, StatusCode::OK);
    assert_eq!(by_responsible.json["status"], "approved");

    let again = call(&state, Method::POST, &validate, Some("RESP-001"), None).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(again.json["error"], "booking_already_accepted");
}

#[tokio::test]
async fn responsible_can_decline_a_request() {
    let state = app_at(requested_at(), vec![booking("B-001", amphi(), BookingStatus::Requested, t(10, 0), t(12, 0))]);

    let reply = call(&state, Method::POST, "/bookings/B-001/decline", Some("RESP-001"), None).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json["status"], "declined");
    assert_eq!(state.notifier.sent(), vec![Notification::Declined("B-001".into())]);
}

// ---------- consultation ----------

#[tokio::test]
async fn booking_is_visible_to_owner_and_responsible_only() {
    let state = app_at(requested_at(), vec![approved_booking()]);

    assert_eq!(call(&state, Method::GET, "/bookings/B-001", Some("A-001"), None).await.status, StatusCode::OK);
    assert_eq!(call(&state, Method::GET, "/bookings/B-001", Some("RESP-001"), None).await.status, StatusCode::OK);
    let other = call(&state, Method::GET, "/bookings/B-001", Some("A-002"), None).await;
    assert_eq!(other.status, StatusCode::FORBIDDEN);
    assert_eq!(other.json["error"], "not_booking_owner");
}

#[tokio::test]
async fn unknown_booking_is_404() {
    let reply = call(&app(), Method::GET, "/bookings/B-404", Some("A-001"), None).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.json["error"], "booking_not_found");
}

// ---------- annulation et check-in ----------

/// Corps de `POST /bookings/{id}/cancel`.
fn cancel_body(reason: &str) -> Option<String> {
    Some(json!({ "reason": reason }).to_string())
}

#[tokio::test]
async fn owner_can_cancel_more_than_2_days_before_with_a_reason() {
    let state = app_at(requested_at(), vec![approved_booking()]);

    let other = call(&state, Method::POST, "/bookings/B-001/cancel", Some("A-002"), cancel_body("Empêchement")).await;
    assert_eq!(other.status, StatusCode::FORBIDDEN);

    let owner = call(&state, Method::POST, "/bookings/B-001/cancel", Some("A-001"), cancel_body("Empêchement")).await;
    assert_eq!(owner.status, StatusCode::OK);
    assert_eq!(owner.json["status"], "cancelled");
    assert_eq!(owner.json["cancelled_by"], "A-001");
    assert_eq!(owner.json["cancellation_reason"], "Empêchement");
}

#[tokio::test]
async fn cancellation_less_than_2_days_before_is_409() {
    let state = app_at(event_date().and_time(t(9, 0)), vec![approved_booking()]);

    let reply = call(&state, Method::POST, "/bookings/B-001/cancel", Some("A-001"), cancel_body("Empêchement")).await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.json["error"], "cancellation_too_late");
}

#[tokio::test]
async fn cancellation_without_reason_is_422() {
    let state = app_at(requested_at(), vec![approved_booking()]);

    let reply = call(&state, Method::POST, "/bookings/B-001/cancel", Some("RESP-001"), cancel_body(" ")).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "invalid_cancellation_reason");
}

#[tokio::test]
async fn responsible_can_cancel_an_approved_booking_at_any_time() {
    let state = app_at(event_date().and_time(t(9, 30)), vec![approved_booking()]);

    let reply =
        call(&state, Method::POST, "/bookings/B-001/cancel", Some("RESP-001"), cancel_body("Salle en travaux")).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json["status"], "cancelled");
    assert_eq!(reply.json["cancelled_by"], "RESP-001");
    assert_eq!(reply.json["cancellation_reason"], "Salle en travaux");
}

#[tokio::test]
async fn check_in_within_15_min_is_accepted() {
    let state = app_at(event_date().and_time(t(10, 5)), vec![approved_booking()]);

    let reply = call(&state, Method::POST, "/bookings/B-001/check-in", Some("A-001"), None).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json["checked_in"], true);
}

#[tokio::test]
async fn late_check_in_is_409_and_booking_becomes_no_show() {
    let state = app_at(event_date().and_time(t(10, 30)), vec![approved_booking()]);

    let reply = call(&state, Method::POST, "/bookings/B-001/check-in", Some("A-001"), None).await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.json["error"], "check_in_too_late");

    let after = call(&state, Method::GET, "/bookings/B-001", Some("A-001"), None).await;
    assert_eq!(after.json["status"], "no_show");
}

// ---------- panne ----------

#[tokio::test]
async fn storage_failure_is_500_without_leaking_details() {
    let state = Arc::new(AppState::<BrokenStorage>::new(
        users(),
        rooms(),
        FailingRepository,
        FakeNotifier::default(),
        FixedClock(requested_at()),
        auth(),
    ));

    let reply = submit(&state, "A-001", &["R-101"], 20, "10:00", "11:00").await;

    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(reply.json["error"], "internal_error");
    assert!(!reply.json["message"].as_str().unwrap().contains("base de données"));
    assert!(state.notifier.sent().is_empty());
}

// ---------- listes ----------

// ---------- authentification ----------

async fn login(email: &str, password: &str) -> Reply {
    let body = json!({ "email": email, "password": password });
    call(&app(), Method::POST, "/auth/login", None, Some(body.to_string())).await
}

#[tokio::test]
async fn login_returns_a_token_that_authenticates_the_user() {
    let state = app();
    let body = json!({ "email": "alice@example.com", "password": "secret" });
    let reply = call(&state, Method::POST, "/auth/login", None, Some(body.to_string())).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json["token_type"], "Bearer");
    assert_eq!(reply.json["user"], json!({ "id": "A-001", "name": "User1", "role": "applicant" }));
    assert!(reply.json["expires_at"].is_string());

    // Le jeton reçu suffit pour les appels suivants.
    let token = reply.json["access_token"].as_str().unwrap();
    let request = Request::builder()
        .uri("/auth/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = router(state).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let me: Value = serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(me["id"], "A-001");
}

#[tokio::test]
async fn wrong_password_and_unknown_email_are_the_same_401() {
    let wrong_password = login("alice@example.com", "nope").await;
    let unknown_email = login("personne@example.com", "secret").await;

    for reply in [&wrong_password, &unknown_email] {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        assert_eq!(reply.json["error"], "invalid_credentials");
        assert!(reply.json.get("access_token").is_none());
    }
    assert_eq!(wrong_password.json, unknown_email.json);
}

#[tokio::test]
async fn login_without_password_is_422() {
    let reply = call(&app(), Method::POST, "/auth/login", None, Some(json!({ "email": "alice@example.com" }).to_string())).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json["error"], "invalid_body");
}

#[tokio::test]
async fn me_requires_a_token() {
    let reply = call(&app(), Method::GET, "/auth/me", None, None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.json["error"], "missing_token");
}

#[tokio::test]
async fn users_are_listed_for_the_responsible_only() {
    let reply = call(&app(), Method::GET, "/users", Some("RESP-001"), None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json[0], json!({ "id": "A-001", "name": "User1", "role": "applicant" }));
    assert_eq!(reply.json[2]["role"], "responsible");

    let applicant = call(&app(), Method::GET, "/users", Some("A-001"), None).await;
    assert_eq!(applicant.status, StatusCode::FORBIDDEN);
    assert_eq!(applicant.json["error"], "missing_role");

    let anonymous = call(&app(), Method::GET, "/users", None, None).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn my_bookings_lists_only_the_callers_bookings() {
    let state = app_at(requested_at(), vec![approved_booking()]);
    submit(&state, "A-002", &["R-101"], 10, "14:00", "15:00").await;

    let mine = call(&state, Method::GET, "/bookings/mine", Some("A-001"), None).await;
    assert_eq!(mine.status, StatusCode::OK);
    assert_eq!(mine.json.as_array().unwrap().len(), 1);
    assert_eq!(mine.json[0]["id"], "B-001");

    let theirs = call(&state, Method::GET, "/bookings/mine", Some("A-002"), None).await;
    assert_eq!(theirs.json.as_array().unwrap().len(), 1);
    assert_eq!(theirs.json[0]["applicant_id"], "A-002");
}

#[tokio::test]
async fn my_bookings_requires_the_user_header() {
    let reply = call(&app(), Method::GET, "/bookings/mine", None, None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn responsible_lists_requests_waiting_for_approval() {
    let state = app_at(
        requested_at(),
        vec![approved_booking(), booking("B-PENDING", amphi(), BookingStatus::Requested, t(14, 0), t(16, 0))],
    );

    let pending = call(&state, Method::GET, "/bookings?status=requested", Some("RESP-001"), None).await;
    assert_eq!(pending.status, StatusCode::OK);
    assert_eq!(pending.json.as_array().unwrap().len(), 1);
    assert_eq!(pending.json[0]["id"], "B-PENDING");

    let all = call(&state, Method::GET, "/bookings", Some("RESP-001"), None).await;
    assert_eq!(all.json.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn applicant_cannot_list_all_bookings() {
    let reply = call(&app(), Method::GET, "/bookings", Some("A-001"), None).await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    assert_eq!(reply.json["error"], "missing_role");
}

#[tokio::test]
async fn unknown_status_filter_is_400() {
    let reply = call(&app(), Method::GET, "/bookings?status=archived", Some("RESP-001"), None).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json["error"], "invalid_query");
}

// ---------- disponibilités ----------

#[tokio::test]
async fn room_availability_shows_busy_slots_and_opening_hours() {
    let state = app_at(requested_at(), vec![approved_booking()]);

    let reply = call(&state, Method::GET, &format!("/rooms/R-101/availability?date={}", event_date()), None, None).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json["room"]["id"], "R-101");
    assert_eq!(reply.json["opening"], json!({ "start": "07:00:00", "end": "19:00:00" }));
    assert_eq!(reply.json["busy"], json!([{ "start": "10:00:00", "end": "12:00:00", "status": "approved", "reason": "Réunion d'équipe" }]));
}

#[tokio::test]
async fn availability_of_unknown_room_is_404() {
    let reply = call(&app(), Method::GET, &format!("/rooms/R-999/availability?date={}", event_date()), None, None).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.json["error"], "room_not_found");
}

#[tokio::test]
async fn availability_without_date_is_400() {
    let reply = call(&app(), Method::GET, "/rooms/R-101/availability", None, None).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json["error"], "invalid_query");
}

// ---------- CORS ----------

const FRONTEND: &str = "http://localhost:5173";

async fn cors_call(request: Request<Body>) -> axum::response::Response {
    let layer = cors_layer(parse_origins(FRONTEND).unwrap());
    router(app()).layer(layer).oneshot(request).await.unwrap()
}

fn preflight(origin: &str) -> Request<Body> {
    Request::builder()
        .method(Method::OPTIONS)
        .uri("/bookings")
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type,authorization")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn cors_preflight_allows_the_frontend_origin_and_authorization_header() {
    let response = cors_call(preflight(FRONTEND)).await;

    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers();
    assert_eq!(headers[header::ACCESS_CONTROL_ALLOW_ORIGIN], FRONTEND);
    let allowed = headers[header::ACCESS_CONTROL_ALLOW_HEADERS].to_str().unwrap();
    assert!(allowed.contains("authorization") && allowed.contains("content-type"), "{allowed}");
}

#[tokio::test]
async fn cors_rejects_other_origins() {
    let response = cors_call(preflight("http://evil.example")).await;

    assert!(response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none());
}

#[tokio::test]
async fn cors_exposes_the_location_header_to_the_frontend() {
    let body = json!({ "room_ids": ["R-101"], "participants": 20, "event_date": event_date(), "event_start": "10:00", "event_end": "11:00", "reason": "Réunion" });
    let request = Request::builder()
        .method(Method::POST)
        .uri("/bookings")
        .header(header::ORIGIN, FRONTEND)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, bearer(&app(), "A-001"))
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = cors_call(request).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], FRONTEND);
    let exposed = response.headers()[header::ACCESS_CONTROL_EXPOSE_HEADERS].to_str().unwrap();
    assert!(exposed.contains("location"), "{exposed}");
}

// ---------- documentation OpenAPI ----------

/// Chaque route documentée doit exister dans le router : un chemin mal recopié dans
/// `#[utoipa::path]` ferait échouer ce test. Une route inconnue d'axum répond 404 sans corps
/// (nos 404 métier ont un corps JSON) et une méthode non routée répond 405.
#[tokio::test]
async fn every_documented_route_exists_in_the_router() {
    let spec = ApiDoc::openapi();
    let mut checked = 0;

    for (path, item) in &spec.paths.paths {
        let concrete = path.replace("{id}", "unknown");
        let operations = [(Method::GET, item.get.is_some()), (Method::POST, item.post.is_some())];
        for (method, documented) in operations {
            if !documented {
                continue;
            }
            let reply = call(&app(), method.clone(), &concrete, Some("A-001"), None).await;
            assert_ne!(reply.status, StatusCode::METHOD_NOT_ALLOWED, "{method} {path} documenté mais pas routé");
            assert!(
                !(reply.status == StatusCode::NOT_FOUND && reply.json.is_null()),
                "{method} {path} documenté mais inconnu du router"
            );
            checked += 1;
        }
    }

    assert_eq!(checked, 13, "nombre d'opérations documentées");
}

#[tokio::test]
async fn openapi_spec_and_swagger_ui_are_served() {
    let spec = call(&app(), Method::GET, SPEC_PATH, None, None).await;
    assert_eq!(spec.status, StatusCode::OK);
    assert_eq!(spec.json["info"]["title"], "Room Booking API");
    assert_eq!(spec.json["components"]["securitySchemes"]["bearer"]["scheme"], "bearer");

    let request = Request::builder().uri(format!("{DOCS_PATH}/")).body(Body::empty()).unwrap();
    let response = router(app()).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let html = response.into_body().collect().await.unwrap().to_bytes();
    assert!(String::from_utf8_lossy(&html).contains("Swagger UI"));
}

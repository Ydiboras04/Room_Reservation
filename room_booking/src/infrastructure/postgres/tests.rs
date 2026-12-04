//! Tests des dépôts PostgreSQL contre une vraie base.
//!
//! Ils ne tournent que si `TEST_DATABASE_URL` est défini (la CI fournit une base) ; sinon ils
//! sont passés sans échouer, pour que `cargo test` marche sans Docker. En local :
//!
//! ```bash
//! docker compose up -d
//! TEST_DATABASE_URL=postgres://room_booking:room_booking@127.0.0.1:5433/room_booking cargo test postgres
//! ```
//!
//! Chaque test utilise des ids de réservation uniques et les supprime à la fin :
//! ils peuvent tourner en parallèle et sur une base qui contient déjà des données.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use sqlx::PgPool;
use uuid::Uuid;

use super::{PgBookingRepository, PgCredentialRepository, PgRoomRepository, PgUserRepository, connect};
use crate::{
    application::ports::{BookingRepository, CredentialRepository, PasswordHasher, RoomRepository, UserRepository},
    infrastructure::Argon2Hasher,
    domain::{
        booking::{Booking, BookingStatus},
        room::{Room, RoomType},
        user::UserRole,
    },
};

/// Pool sur la base de test, migrations appliquées ; `None` si aucune base n'est configurée.
async fn test_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("TEST_DATABASE_URL non défini : test PostgreSQL ignoré");
        return None;
    };
    Some(connect(&url).await.expect("connexion à la base de test"))
}

fn t(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}

fn event_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
}

fn requested_at() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 11, 25).unwrap().and_hms_opt(9, 0, 0).unwrap()
}

fn unique_id() -> String {
    format!("TEST-{}", Uuid::new_v4())
}

/// Réservation de A-001 (données de départ) sur les salles données, construite par le domaine.
async fn new_booking(pool: &PgPool, room_ids: &[&str], start: NaiveTime, end: NaiveTime) -> Booking {
    let users = PgUserRepository::new(pool.clone());
    let rooms = PgRoomRepository::new(pool.clone());
    let applicant = users.find_by_id("A-001").await.unwrap().expect("utilisateur A-001 (seed)");
    let mut booked = Vec::new();
    for id in room_ids {
        booked.push(rooms.find_by_id(id).await.unwrap().expect("salle du seed"));
    }
    Booking::new(
        unique_id(),
        applicant,
        booked,
        BookingStatus::Requested,
        10,
        event_date(),
        start,
        end,
        requested_at(),
        "Test PostgreSQL".into(),
    )
    .unwrap()
}

async fn cleanup(pool: &PgPool, ids: &[&str]) {
    sqlx::query("DELETE FROM bookings WHERE id = ANY($1)")
        .bind(ids.iter().map(|id| id.to_string()).collect::<Vec<_>>())
        .execute(pool)
        .await
        .unwrap();
}

fn ids(bookings: &[Booking]) -> Vec<&str> {
    bookings.iter().map(Booking::get_id).collect()
}

#[tokio::test]
async fn seed_data_is_loaded() {
    let Some(pool) = test_pool().await else { return };
    let users = PgUserRepository::new(pool.clone());
    let rooms = PgRoomRepository::new(pool.clone());

    let responsible = users.find_by_id("RESP-001").await.unwrap().unwrap();
    assert_eq!(responsible.get_role(), UserRole::Responsible);
    assert!(users.find_by_id("inconnu").await.unwrap().is_none());

    let amphi = rooms.find_by_id("R-001").await.unwrap().unwrap();
    assert_eq!((amphi.get_name(), amphi.get_capacity(), amphi.get_kind()), ("Amphi A", 100, RoomType::Amphi));
    let all = rooms.find_all().await.unwrap();
    assert!(["R-001", "R-101", "R-102"].iter().all(|id| all.iter().any(|r| r.get_id() == *id)));
}

#[tokio::test]
async fn room_save_inserts_then_updates() {
    let Some(pool) = test_pool().await else { return };
    let rooms = PgRoomRepository::new(pool.clone());
    let id = unique_id();

    rooms.save(Room::new(id.clone(), "Salle test".into(), 12, RoomType::Standard, true).unwrap()).await.unwrap();
    rooms.save(Room::new(id.clone(), "Salle renommée".into(), 15, RoomType::Amphi, false).unwrap()).await.unwrap();

    let saved = rooms.find_by_id(&id).await.unwrap().unwrap();
    assert_eq!((saved.get_name(), saved.get_capacity(), saved.get_kind(), saved.is_free()), ("Salle renommée", 15, RoomType::Amphi, false));
    sqlx::query("DELETE FROM rooms WHERE id = $1").bind(&id).execute(&pool).await.unwrap();
}

#[tokio::test]
async fn booking_round_trip_keeps_every_field() {
    let Some(pool) = test_pool().await else { return };
    let repo = PgBookingRepository::new(pool.clone());
    // Deux salles, dans un ordre qui n'est pas l'ordre alphabétique : il doit être conservé.
    let mut booking = new_booking(&pool, &["R-102", "R-101"], t(10, 0), t(12, 0)).await;
    booking.auto_validate(); // salles standard : approuvée, salles occupées
    booking.mark_reminder_sent();
    repo.save(booking.clone()).await.unwrap();

    let loaded = repo.find_by_id(booking.get_id()).await.unwrap().expect("réservation enregistrée");
    assert_eq!(*loaded.get_status(), BookingStatus::Approved);
    assert_eq!(loaded.get_applicant().get_id(), "A-001");
    assert_eq!(loaded.get_rooms().iter().map(Room::get_id).collect::<Vec<_>>(), ["R-102", "R-101"]);
    assert!(loaded.get_rooms().iter().all(|r| !r.is_free()));
    assert_eq!(loaded.get_participants(), 10);
    assert_eq!(loaded.get_event_date(), event_date());
    assert_eq!((loaded.get_event_start(), loaded.get_event_end()), (t(10, 0), t(12, 0)));
    assert_eq!(loaded.get_requested_at(), requested_at());
    assert_eq!(loaded.get_reason(), "Test PostgreSQL");
    assert!(loaded.is_reminder_sent() && !loaded.is_checked_in() && !loaded.is_expired());
    assert!(loaded.get_cancellation().is_none());

    cleanup(&pool, &[booking.get_id()]).await;
}

#[tokio::test]
async fn saving_again_updates_status_rooms_and_cancellation() {
    let Some(pool) = test_pool().await else { return };
    let repo = PgBookingRepository::new(pool.clone());
    let mut booking = new_booking(&pool, &["R-101"], t(14, 0), t(15, 0)).await;
    booking.approve();
    repo.save(booking.clone()).await.unwrap();

    // Annulée longtemps avant le début (R6) : statut, salles libérées et motif enregistrés.
    booking.cancel(requested_at(), "Plus besoin").unwrap();
    repo.save(booking.clone()).await.unwrap();

    let loaded = repo.find_by_id(booking.get_id()).await.unwrap().unwrap();
    assert_eq!(*loaded.get_status(), BookingStatus::Cancelled);
    assert!(loaded.get_rooms().iter().all(Room::is_free));
    let cancellation = loaded.get_cancellation().unwrap();
    assert_eq!((cancellation.cancelled_by.as_str(), cancellation.reason.as_str()), ("A-001", "Plus besoin"));

    cleanup(&pool, &[booking.get_id()]).await;
}

#[tokio::test]
async fn finders_filter_like_the_in_memory_repository() {
    let Some(pool) = test_pool().await else { return };
    let repo = PgBookingRepository::new(pool.clone());

    let pending = new_booking(&pool, &["R-001"], t(8, 0), t(9, 0)).await; // amphi : en attente
    let mut approved = new_booking(&pool, &["R-101"], t(9, 0), t(10, 0)).await;
    approved.auto_validate();
    let mut declined = new_booking(&pool, &["R-001"], t(16, 0), t(17, 0)).await;
    declined.decline();
    for booking in [&pending, &approved, &declined] {
        repo.save(booking.clone()).await.unwrap();
    }
    let ours = [pending.get_id(), approved.get_id(), declined.get_id()];
    let only_ours = |found: Vec<Booking>| -> Vec<String> {
        ids(&found).into_iter().filter(|id| ours.contains(id)).map(String::from).collect()
    };

    let by_date = only_ours(repo.find_by_date(event_date()).await.unwrap());
    assert_eq!(by_date.len(), 3);
    assert!(only_ours(repo.find_by_date(event_date().succ_opt().unwrap()).await.unwrap()).is_empty());

    assert_eq!(only_ours(repo.find_by_applicant("A-001").await.unwrap()).len(), 3);
    assert!(only_ours(repo.find_by_applicant("A-002").await.unwrap()).is_empty());

    assert_eq!(only_ours(repo.find_by_status(BookingStatus::Requested).await.unwrap()), [pending.get_id()]);
    assert_eq!(only_ours(repo.find_by_status(BookingStatus::Declined).await.unwrap()), [declined.get_id()]);

    let mut active = only_ours(repo.find_active().await.unwrap());
    active.sort();
    let mut expected = vec![pending.get_id().to_string(), approved.get_id().to_string()];
    expected.sort();
    assert_eq!(active, expected);

    assert_eq!(only_ours(repo.find_all().await.unwrap()).len(), 3);
    cleanup(&pool, &ours).await;
}

#[tokio::test]
async fn expired_request_is_no_longer_active() {
    let Some(pool) = test_pool().await else { return };
    let repo = PgBookingRepository::new(pool.clone());
    let mut booking = new_booking(&pool, &["R-001"], t(11, 0), t(12, 0)).await;
    booking.update_expiry(requested_at() + chrono::TimeDelta::hours(25)).unwrap();
    assert!(booking.is_expired());
    repo.save(booking.clone()).await.unwrap();

    let active = repo.find_active().await.unwrap();
    assert!(!ids(&active).contains(&booking.get_id()));
    assert!(repo.find_by_id(booking.get_id()).await.unwrap().unwrap().is_expired());

    cleanup(&pool, &[booking.get_id()]).await;
}

#[tokio::test]
async fn demo_accounts_log_in_with_their_email_in_any_case() {
    let Some(pool) = test_pool().await else { return };
    let credentials = PgCredentialRepository::new(pool.clone());

    let found = credentials.find_by_email("Responsable@Example.com").await.unwrap().expect("compte de démo");
    assert_eq!(found.user_id, "RESP-001");
    assert!(Argon2Hasher.verify("demo1234", Some(&found.password_hash)).await);
    assert!(!Argon2Hasher.verify("demo12345", Some(&found.password_hash)).await);

    assert!(credentials.find_by_email("personne@example.com").await.unwrap().is_none());
}

#[tokio::test]
async fn email_is_unique_regardless_of_case() {
    let Some(pool) = test_pool().await else { return };
    let duplicate = sqlx::query(
        "INSERT INTO users (id, name, role, email, password_hash) VALUES ($1, 'Doublon', 'applicant', 'ALICE@example.com', 'x')",
    )
    .bind(unique_id())
    .execute(&pool)
    .await;

    assert!(duplicate.is_err(), "deux comptes ne doivent pas partager un email");
}

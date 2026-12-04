use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::{PgPool, Row, postgres::PgRow};

use super::{role_from_db, room_repository::room_from_row, small_from_db, status_from_db, status_to_db};
use crate::{
    application::ports::{BookingRepository, RepositoryError},
    domain::{
        booking::{Booking, BookingSnapshot, BookingStatus, Cancellation},
        room::Room,
        user::User,
    },
};

/// Réservations dans les tables `bookings` (une ligne par réservation) et
/// `booking_rooms` (ses salles, dans l'ordre).
#[derive(Clone)]
pub struct PgBookingRepository {
    pool: PgPool,
}

impl PgBookingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// `SELECT` des réservations avec leur demandeur, suivi du filtre donné.
/// Une macro plutôt qu'un `format!` : sqlx n'accepte que du SQL littéral (pas de concaténation
/// à l'exécution, donc pas d'injection possible) ; les valeurs passent par `$1`, `$2`…
macro_rules! select_bookings {
    ($filter:literal) => {
        concat!(
            "SELECT b.id, b.status, b.participants, b.event_date, b.event_start, b.event_end,
                    b.expired, b.checked_in, b.reminder_sent, b.requested_at, b.reason,
                    b.cancelled_by, b.cancellation_reason,
                    u.id AS applicant_id, u.name AS applicant_name, u.role AS applicant_role
             FROM bookings b
             JOIN users u ON u.id = b.applicant_id ",
            $filter,
            " ORDER BY b.requested_at, b.id"
        )
    };
}

impl PgBookingRepository {
    /// Complète les lignes de `bookings` avec leurs salles (une seule requête pour toutes).
    async fn with_rooms(&self, rows: Vec<PgRow>) -> Result<Vec<Booking>, RepositoryError> {
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let ids = rows.iter().map(|row| row.try_get::<String, _>("id")).collect::<Result<Vec<_>, _>>()?;

        // `br.is_free` : disponibilité de la salle pour cette réservation, pas celle du catalogue.
        let room_rows = sqlx::query(
            "SELECT br.booking_id, r.id, r.name, r.capacity, r.kind, br.is_free
             FROM booking_rooms br
             JOIN rooms r ON r.id = br.room_id
             WHERE br.booking_id = ANY($1)
             ORDER BY br.booking_id, br.position",
        )
        .bind(&ids)
        .fetch_all(&self.pool)
        .await?;

        let mut rooms_by_booking: HashMap<String, Vec<Room>> = HashMap::new();
        for row in &room_rows {
            rooms_by_booking.entry(row.try_get("booking_id")?).or_default().push(room_from_row(row)?);
        }

        rows.iter()
            .map(|row| {
                let id: String = row.try_get("id")?;
                let rooms = rooms_by_booking.remove(&id).unwrap_or_default();
                booking_from_row(row, rooms)
            })
            .collect()
    }

    async fn fetch(&self, query: sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments>) -> Result<Vec<Booking>, RepositoryError> {
        let rows = query.fetch_all(&self.pool).await?;
        self.with_rooms(rows).await
    }
}

fn booking_from_row(row: &PgRow, rooms: Vec<Room>) -> Result<Booking, RepositoryError> {
    let applicant = User::new(
        row.try_get("applicant_id")?,
        row.try_get("applicant_name")?,
        role_from_db(row.try_get("applicant_role")?)?,
    );
    let cancelled_by: Option<String> = row.try_get("cancelled_by")?;
    let cancellation_reason: Option<String> = row.try_get("cancellation_reason")?;
    let cancellation = match (cancelled_by, cancellation_reason) {
        (Some(cancelled_by), Some(reason)) => Some(Cancellation { cancelled_by, reason }),
        _ => None,
    };

    Ok(Booking::restore(BookingSnapshot {
        id: row.try_get("id")?,
        applicant,
        rooms,
        status: status_from_db(row.try_get("status")?)?,
        participants: small_from_db("bookings.participants", row.try_get("participants")?)?,
        event_date: row.try_get("event_date")?,
        event_start: row.try_get("event_start")?,
        event_end: row.try_get("event_end")?,
        expired: row.try_get("expired")?,
        checked_in: row.try_get("checked_in")?,
        reminder_sent: row.try_get("reminder_sent")?,
        requested_at: row.try_get("requested_at")?,
        reason: row.try_get("reason")?,
        cancellation,
    }))
}

impl BookingRepository for PgBookingRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Booking>, RepositoryError> {
        let mut found = self.fetch(sqlx::query(select_bookings!("WHERE b.id = $1")).bind(id)).await?;
        Ok(found.pop())
    }

    async fn find_by_date(&self, date: NaiveDate) -> Result<Vec<Booking>, RepositoryError> {
        self.fetch(sqlx::query(select_bookings!("WHERE b.event_date = $1")).bind(date)).await
    }

    async fn find_by_applicant(&self, applicant_id: &str) -> Result<Vec<Booking>, RepositoryError> {
        self.fetch(sqlx::query(select_bookings!("WHERE b.applicant_id = $1")).bind(applicant_id)).await
    }

    async fn find_by_status(&self, status: BookingStatus) -> Result<Vec<Booking>, RepositoryError> {
        self.fetch(sqlx::query(select_bookings!("WHERE b.status = $1")).bind(status_to_db(status))).await
    }

    async fn find_all(&self) -> Result<Vec<Booking>, RepositoryError> {
        self.fetch(sqlx::query(select_bookings!(""))).await
    }

    /// Même définition que `Booking::blocks_slot` : en attente non expirée, ou approuvée.
    async fn find_active(&self) -> Result<Vec<Booking>, RepositoryError> {
        self.fetch(sqlx::query(select_bookings!(
            "WHERE (b.status = 'requested' AND NOT b.expired) OR b.status = 'approved'"
        )))
        .await
    }

    /// Insère ou met à jour la réservation et remplace ses salles, dans une transaction :
    /// soit tout est enregistré, soit rien.
    async fn save(&self, booking: Booking) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await?;
        let cancellation = booking.get_cancellation();

        sqlx::query(
            "INSERT INTO bookings (
                 id, applicant_id, status, participants, event_date, event_start, event_end,
                 expired, checked_in, reminder_sent, requested_at, reason,
                 cancelled_by, cancellation_reason)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
             ON CONFLICT (id) DO UPDATE SET
                 applicant_id = EXCLUDED.applicant_id, status = EXCLUDED.status,
                 participants = EXCLUDED.participants, event_date = EXCLUDED.event_date,
                 event_start = EXCLUDED.event_start, event_end = EXCLUDED.event_end,
                 expired = EXCLUDED.expired, checked_in = EXCLUDED.checked_in,
                 reminder_sent = EXCLUDED.reminder_sent, requested_at = EXCLUDED.requested_at,
                 reason = EXCLUDED.reason, cancelled_by = EXCLUDED.cancelled_by,
                 cancellation_reason = EXCLUDED.cancellation_reason",
        )
        .bind(booking.get_id())
        .bind(booking.get_applicant().get_id())
        .bind(status_to_db(*booking.get_status()))
        .bind(i16::from(booking.get_participants()))
        .bind(booking.get_event_date())
        .bind(booking.get_event_start())
        .bind(booking.get_event_end())
        .bind(booking.is_expired())
        .bind(booking.is_checked_in())
        .bind(booking.is_reminder_sent())
        .bind(booking.get_requested_at())
        .bind(booking.get_reason())
        .bind(cancellation.map(|c| c.cancelled_by.as_str()))
        .bind(cancellation.map(|c| c.reason.as_str()))
        .execute(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM booking_rooms WHERE booking_id = $1")
            .bind(booking.get_id())
            .execute(&mut *tx)
            .await?;

        for (position, room) in booking.get_rooms().iter().enumerate() {
            let position = i16::try_from(position)
                .map_err(|_| RepositoryError::storage("trop de salles dans une même réservation"))?;
            sqlx::query("INSERT INTO booking_rooms (booking_id, room_id, position, is_free) VALUES ($1, $2, $3, $4)")
                .bind(booking.get_id())
                .bind(room.get_id())
                .bind(position)
                .bind(room.is_free())
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }
}

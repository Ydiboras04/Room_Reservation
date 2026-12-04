//! Dépôts PostgreSQL (sqlx) : la même interface que les dépôts en mémoire, mais les données
//! survivent au redémarrage.
//!
//! - Le schéma vit dans `migrations/` ; [`connect`] l'applique au démarrage.
//! - Les requêtes sont vérifiées à l'exécution (`sqlx::query`), pas à la compilation :
//!   compiler le projet ne demande donc aucune base.
//! - Les enums du domaine sont rangés en texte (`'requested'`, `'amphi'`…), contrôlés par des
//!   `CHECK` côté SQL ; les conversions sont regroupées ici.

use std::time::Duration;

use sqlx::{
    PgPool,
    migrate::Migrator,
    postgres::PgPoolOptions,
};

use crate::{
    application::ports::RepositoryError,
    domain::{booking::BookingStatus, room::RoomType, user::UserRole},
};

mod booking_repository;
mod credential_repository;
mod room_repository;
mod user_repository;

pub use booking_repository::PgBookingRepository;
pub use credential_repository::PgCredentialRepository;
pub use room_repository::PgRoomRepository;
pub use user_repository::PgUserRepository;

/// Migrations embarquées dans le binaire à la compilation.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Ouvre un pool de connexions puis applique les migrations en attente.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        RepositoryError::storage(error)
    }
}

/// Valeur inattendue lue en base (la base a été modifiée à la main, ou le schéma a dérivé).
fn corrupted(what: &str, value: &str) -> RepositoryError {
    RepositoryError::storage(format!("valeur inconnue en base pour {what} : {value:?}"))
}

fn role_to_db(role: UserRole) -> &'static str {
    match role {
        UserRole::Applicant => "applicant",
        UserRole::Responsible => "responsible",
    }
}

fn role_from_db(value: &str) -> Result<UserRole, RepositoryError> {
    match value {
        "applicant" => Ok(UserRole::Applicant),
        "responsible" => Ok(UserRole::Responsible),
        other => Err(corrupted("users.role", other)),
    }
}

fn kind_to_db(kind: RoomType) -> &'static str {
    match kind {
        RoomType::Standard => "standard",
        RoomType::Amphi => "amphi",
    }
}

fn kind_from_db(value: &str) -> Result<RoomType, RepositoryError> {
    match value {
        "standard" => Ok(RoomType::Standard),
        "amphi" => Ok(RoomType::Amphi),
        other => Err(corrupted("rooms.kind", other)),
    }
}

fn status_to_db(status: BookingStatus) -> &'static str {
    match status {
        BookingStatus::Requested => "requested",
        BookingStatus::Approved => "approved",
        BookingStatus::Declined => "declined",
        BookingStatus::Cancelled => "cancelled",
        BookingStatus::NoShow => "no_show",
    }
}

fn status_from_db(value: &str) -> Result<BookingStatus, RepositoryError> {
    match value {
        "requested" => Ok(BookingStatus::Requested),
        "approved" => Ok(BookingStatus::Approved),
        "declined" => Ok(BookingStatus::Declined),
        "cancelled" => Ok(BookingStatus::Cancelled),
        "no_show" => Ok(BookingStatus::NoShow),
        other => Err(corrupted("bookings.status", other)),
    }
}

/// `u8` du domaine ↔ `SMALLINT` (les `CHECK` SQL garantissent 0..=255).
fn small_from_db(what: &str, value: i16) -> Result<u8, RepositoryError> {
    u8::try_from(value).map_err(|_| corrupted(what, &value.to_string()))
}

#[cfg(test)]
mod tests;

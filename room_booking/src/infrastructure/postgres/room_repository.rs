use sqlx::{PgPool, Row, postgres::PgRow};

use super::{kind_from_db, kind_to_db, small_from_db};
use crate::{
    application::ports::{RepositoryError, RoomRepository},
    domain::room::Room,
};

/// Catalogue des salles dans la table `rooms`.
#[derive(Clone)]
pub struct PgRoomRepository {
    pool: PgPool,
}

impl PgRoomRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Lit une salle depuis les colonnes `id, name, capacity, kind, is_free`
/// (aussi utilisé pour les salles d'une réservation).
pub(super) fn room_from_row(row: &PgRow) -> Result<Room, RepositoryError> {
    let capacity = small_from_db("rooms.capacity", row.try_get("capacity")?)?;
    Room::new(
        row.try_get("id")?,
        row.try_get("name")?,
        capacity,
        kind_from_db(row.try_get("kind")?)?,
        row.try_get("is_free")?,
    )
    .map_err(|error| RepositoryError::storage(format!("salle invalide en base : {error}")))
}

impl RoomRepository for PgRoomRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Room>, RepositoryError> {
        sqlx::query("SELECT id, name, capacity, kind, is_free FROM rooms WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .as_ref()
            .map(room_from_row)
            .transpose()
    }

    async fn find_all(&self) -> Result<Vec<Room>, RepositoryError> {
        sqlx::query("SELECT id, name, capacity, kind, is_free FROM rooms ORDER BY id")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(room_from_row)
            .collect()
    }

    async fn save(&self, room: Room) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO rooms (id, name, capacity, kind, is_free) VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (id) DO UPDATE SET
                 name = EXCLUDED.name, capacity = EXCLUDED.capacity,
                 kind = EXCLUDED.kind, is_free = EXCLUDED.is_free",
        )
        .bind(room.get_id())
        .bind(room.get_name())
        .bind(i16::from(room.get_capacity()))
        .bind(kind_to_db(room.get_kind()))
        .bind(room.is_free())
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

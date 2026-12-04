use sqlx::{PgPool, Row, postgres::PgRow};

use super::{role_from_db, role_to_db};
use crate::{
    application::ports::{RepositoryError, UserRepository},
    domain::user::User,
};

/// Utilisateurs dans la table `users`.
#[derive(Clone)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn user_from_row(row: &PgRow) -> Result<User, RepositoryError> {
    Ok(User::new(row.try_get("id")?, row.try_get("name")?, role_from_db(row.try_get("role")?)?))
}

impl UserRepository for PgUserRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<User>, RepositoryError> {
        sqlx::query("SELECT id, name, role FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .as_ref()
            .map(user_from_row)
            .transpose()
    }

    async fn find_all(&self) -> Result<Vec<User>, RepositoryError> {
        sqlx::query("SELECT id, name, role FROM users ORDER BY id")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(user_from_row)
            .collect()
    }

    async fn save(&self, user: User) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO users (id, name, role) VALUES ($1, $2, $3)
             ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, role = EXCLUDED.role",
        )
        .bind(user.get_id())
        .bind(user.get_name())
        .bind(role_to_db(user.get_role()))
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

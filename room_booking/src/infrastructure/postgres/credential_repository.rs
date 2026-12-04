use sqlx::{PgPool, Row};

use crate::application::ports::{CredentialRepository, Credentials, RepositoryError};

/// Identifiants rangés dans la table `users` (colonnes `email` et `password_hash`).
/// Un utilisateur sans ces colonnes existe mais ne peut pas se connecter.
#[derive(Clone)]
pub struct PgCredentialRepository {
    pool: PgPool,
}

impl PgCredentialRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl CredentialRepository for PgCredentialRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<Credentials>, RepositoryError> {
        // `lower(email)` : utilise l'index unique `users_email_key`.
        let Some(row) = sqlx::query(
            "SELECT id, email, password_hash FROM users
             WHERE lower(email) = lower($1) AND password_hash IS NOT NULL",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?
        else {
            return Ok(None);
        };
        Ok(Some(Credentials {
            user_id: row.try_get("id")?,
            email: row.try_get("email")?,
            password_hash: row.try_get("password_hash")?,
        }))
    }
}

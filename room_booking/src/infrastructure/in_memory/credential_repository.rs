use std::sync::RwLock;

use super::read;
use crate::application::ports::{CredentialRepository, Credentials, RepositoryError};

/// Identifiants de connexion en mémoire.
#[derive(Default)]
pub struct InMemoryCredentialRepository {
    credentials: RwLock<Vec<Credentials>>,
}

impl InMemoryCredentialRepository {
    pub fn with(credentials: Vec<Credentials>) -> Self {
        Self { credentials: RwLock::new(credentials) }
    }
}

impl CredentialRepository for InMemoryCredentialRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<Credentials>, RepositoryError> {
        Ok(read(&self.credentials)?.iter().find(|c| c.email.eq_ignore_ascii_case(email)).cloned())
    }
}

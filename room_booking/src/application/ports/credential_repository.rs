use crate::application::ports::RepositoryError;

/// Ce qu'il faut pour vérifier une connexion : à quel utilisateur appartient l'email,
/// et l'empreinte de son mot de passe (jamais le mot de passe lui-même).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub user_id: String,
    pub email: String,
    /// Empreinte au format produit par le `PasswordHasher` (PHC `$argon2id$…`).
    pub password_hash: String,
}

/// Identifiants de connexion des utilisateurs. Les comptes sont créés directement en base :
/// pas d'inscription, donc pas de méthode d'écriture dans ce port.
/// (Asynchrone et partagé : voir `BookingRepository`.)
pub trait CredentialRepository: Send + Sync {
    /// Recherche sans tenir compte de la casse (`Alice@Example.com` = `alice@example.com`).
    fn find_by_email(&self, email: &str) -> impl Future<Output = Result<Option<Credentials>, RepositoryError>> + Send;
}

use crate::{
    application::{
        errors::ApplicationError,
        ports::{CredentialRepository, PasswordHasher, UserRepository},
    },
    domain::user::User,
};

/// Use case « Se connecter » : vérifie l'email et le mot de passe, renvoie l'utilisateur.
///
/// Émettre le jeton de session n'est pas son affaire (c'est l'adaptateur HTTP qui le fait).
/// Email inconnu et mot de passe faux donnent la même erreur, en un temps comparable :
/// l'appelant ne peut pas savoir quels emails ont un compte.
pub async fn authenticate(
    email: &str,
    password: &str,
    credentials: &impl CredentialRepository,
    users: &impl UserRepository,
    hasher: &impl PasswordHasher,
) -> Result<User, ApplicationError> {
    let found = credentials.find_by_email(email.trim()).await?;
    let hash = found.as_ref().map(|c| c.password_hash.as_str());

    if !hasher.verify(password, hash).await {
        return Err(ApplicationError::InvalidCredentials);
    }
    // `verify` ne renvoie `true` qu'avec une empreinte, donc des identifiants trouvés.
    let found = found.ok_or(ApplicationError::InvalidCredentials)?;
    users
        .find_by_id(&found.user_id)
        .await?
        // Identifiants sans utilisateur : la base est incohérente, on refuse la connexion.
        .ok_or(ApplicationError::InvalidCredentials)
}

#[cfg(test)]
mod tests {
    use super::authenticate;
    use crate::{
        application::{
            errors::ApplicationError,
            fakes::{FailingRepository, FakeHasher, InMemoryCredentialRepository, InMemoryUserRepository},
            ports::Credentials,
        },
        domain::user::tests::{applicant, responsible},
    };

    fn credentials() -> InMemoryCredentialRepository {
        InMemoryCredentialRepository::with(vec![
            Credentials { user_id: "A-001".into(), email: "alice@example.com".into(), password_hash: FakeHasher::hash("secret") },
            // Identifiants orphelins : l'utilisateur n'existe pas.
            Credentials { user_id: "GHOST".into(), email: "ghost@example.com".into(), password_hash: FakeHasher::hash("secret") },
        ])
    }

    fn users() -> InMemoryUserRepository {
        InMemoryUserRepository::with(vec![applicant(), responsible()])
    }

    #[tokio::test]
    async fn right_email_and_password_return_the_user() {
        let user = authenticate("alice@example.com", "secret", &credentials(), &users(), &FakeHasher::default()).await.unwrap();

        assert_eq!(user.get_id(), "A-001");
    }

    #[tokio::test]
    async fn email_ignores_case_and_surrounding_spaces() {
        let user = authenticate("  Alice@Example.COM ", "secret", &credentials(), &users(), &FakeHasher::default()).await.unwrap();

        assert_eq!(user.get_id(), "A-001");
    }

    #[tokio::test]
    async fn wrong_password_and_unknown_email_give_the_same_error() {
        let wrong_password = authenticate("alice@example.com", "nope", &credentials(), &users(), &FakeHasher::default()).await;
        let unknown_email = authenticate("bob@example.com", "secret", &credentials(), &users(), &FakeHasher::default()).await;

        assert!(matches!(wrong_password, Err(ApplicationError::InvalidCredentials)));
        assert!(matches!(unknown_email, Err(ApplicationError::InvalidCredentials)));
    }

    #[tokio::test]
    async fn unknown_email_still_runs_the_hasher() {
        let hasher = FakeHasher::default();
        let _ = authenticate("bob@example.com", "secret", &credentials(), &users(), &hasher).await;

        // Un calcul a bien eu lieu, sans empreinte : même durée qu'avec un email connu.
        assert_eq!(hasher.calls(), vec![None]);
    }

    #[tokio::test]
    async fn credentials_without_user_are_refused() {
        let result = authenticate("ghost@example.com", "secret", &credentials(), &users(), &FakeHasher::default()).await;

        assert!(matches!(result, Err(ApplicationError::InvalidCredentials)));
    }

    #[tokio::test]
    async fn storage_failure_is_not_reported_as_bad_credentials() {
        let result = authenticate("alice@example.com", "secret", &credentials(), &FailingRepository, &FakeHasher::default()).await;

        assert!(matches!(result, Err(ApplicationError::Repository(_))));
    }
}

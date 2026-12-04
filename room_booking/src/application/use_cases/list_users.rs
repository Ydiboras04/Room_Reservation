use crate::{
    application::{errors::ApplicationError, ports::UserRepository, use_cases::common::load_user},
    domain::user::{User, UserRole},
};

/// Use case « Lister les utilisateurs » : réservé au responsable
/// (pour afficher le nom des demandeurs dans la liste des réservations).
pub async fn list_users(caller_id: &str, users: &impl UserRepository) -> Result<Vec<User>, ApplicationError> {
    load_user(users, caller_id).await?.ensure_role(UserRole::Responsible)?;
    Ok(users.find_all().await?)
}

#[cfg(test)]
mod tests {
    use super::list_users;
    use crate::{
        application::{errors::ApplicationError, fakes::InMemoryUserRepository},
        domain::user::tests::{applicant, responsible},
    };

    fn users() -> InMemoryUserRepository {
        InMemoryUserRepository::with(vec![applicant(), responsible()])
    }

    #[tokio::test]
    async fn responsible_sees_every_user() {
        assert_eq!(list_users("RESP-001", &users()).await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn applicant_is_refused() {
        assert!(matches!(list_users("A-001", &users()).await, Err(ApplicationError::User(_))));
    }
}

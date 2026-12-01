#![allow(dead_code)]

use crate::{
    application::{
        errors::ApplicationError,
        ports::{BookingRepository, Clock, Notifier, UserRepository},
        use_cases::common::{load_booking, load_owned_booking, load_user},
    },
    domain::{booking::Booking, user::UserRole},
};

/// Sous-processus « Annulation » (toujours avec un motif) :
/// « Demande d'annulation » → « Vérifier le délai (R6) » → « ≥ 2 jours avant ? »
///   - Oui → « Libérer le créneau et notifier » → Annulée
///   - Non → Annulation refusée
///
/// 1. charge l'appelant et la réservation ;
/// 2. responsable : annule n'importe quelle réservation en attente ou approuvée, sans délai ;
///    demandeur : seulement la sienne, et le domaine applique R6 (≥ 2 jours avant) ;
/// 3. enregistre et notifie.
pub async fn cancel_booking(
    booking_id: &str,
    user_id: &str,
    reason: &str,
    users: &impl UserRepository,
    repo: &impl BookingRepository,
    clock: &impl Clock,
    notifier: &impl Notifier,
) -> Result<Booking, ApplicationError> {
    let user = load_user(users, user_id).await?;

    // En cas d'échec, l'annulation ne modifie pas la réservation : rien à enregistrer.
    let booking = if user.has_role(UserRole::Responsible) {
        let mut booking = load_booking(repo, booking_id).await?;
        user.cancel_booking(&mut booking, reason)?;
        booking
    } else {
        let mut booking = load_owned_booking(repo, booking_id, user_id).await?;
        booking.cancel(clock.now(), reason)?;
        booking
    };

    repo.save(booking.clone()).await?;
    notifier.notify_cancelled(&booking).await;
    Ok(booking)
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use crate::{
        application::{
            errors::ApplicationError,
            fakes::{FakeNotifier, FixedClock, InMemoryBookingRepository, Notification, users},
            ports::BookingRepository,
            use_cases::cancel_booking::cancel_booking,
        },
        domain::{
            booking::{
                BookingStatus,
                tests::{before_start, booking, event_date, salle_101, t},
            },
            errors::BookingError,
        },
    };

    /// Réservation B-001 de 10h à 12h, faite par A-001.
    fn repo_with(status: BookingStatus) -> InMemoryBookingRepository {
        let mut b = booking("B-001", salle_101(), BookingStatus::Requested, t(10, 0), t(12, 0));
        if status == BookingStatus::Approved {
            b.approve(); // bloque réellement les salles
        } else if status != BookingStatus::Requested {
            b = booking("B-001", salle_101(), status, t(10, 0), t(12, 0));
        }
        InMemoryBookingRepository::with(vec![b])
    }

    #[tokio::test]
    async fn approved_booking_is_cancelled_rooms_released_and_notified() {
        let repo = repo_with(BookingStatus::Approved);
        let clock = FixedClock(before_start(TimeDelta::days(3)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-001", "A-001", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(result.is_ok());
        let saved = repo.find_by_id("B-001").await.unwrap().unwrap();
        assert_eq!(*saved.get_status(), BookingStatus::Cancelled);
        assert!(saved.get_rooms().iter().all(|r| r.is_free()));
        assert!(!saved.blocks_slot());
        assert_eq!(notifier.sent(), vec![Notification::Cancelled("B-001".into())]);
    }

    #[tokio::test]
    async fn pending_booking_can_be_cancelled() {
        let repo = repo_with(BookingStatus::Requested);
        let clock = FixedClock(before_start(TimeDelta::days(3)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-001", "A-001", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(result.is_ok());
        assert_eq!(*repo.find_by_id("B-001").await.unwrap().unwrap().get_status(), BookingStatus::Cancelled);
    }

    #[tokio::test]
    async fn cancellation_exactly_2_days_before_is_accepted() {
        let repo = repo_with(BookingStatus::Approved);
        let clock = FixedClock(before_start(TimeDelta::hours(48)));
        let notifier = FakeNotifier::default();

        assert!(cancel_booking("B-001", "A-001", "Empêchement", &users(), &repo, &clock, &notifier).await.is_ok());
    }

    #[tokio::test]
    async fn cancellation_less_than_2_days_before_is_refused_and_nothing_changes() {
        // Réservation à 10h, annulation 47 h avant → R6
        let repo = repo_with(BookingStatus::Approved);
        let clock = FixedClock(before_start(TimeDelta::hours(47)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-001", "A-001", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(matches!(result, Err(ApplicationError::Booking(BookingError::AnnulationTooLate))));
        let saved = repo.find_by_id("B-001").await.unwrap().unwrap();
        assert_eq!(*saved.get_status(), BookingStatus::Approved);
        assert!(saved.get_rooms().iter().all(|r| !r.is_free()));
        assert!(notifier.sent().is_empty());
    }

    #[tokio::test]
    async fn another_applicant_cannot_cancel() {
        let repo = repo_with(BookingStatus::Approved);
        let clock = FixedClock(before_start(TimeDelta::days(3)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-001", "A-002", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(matches!(
            result,
            Err(ApplicationError::NotBookingOwner { booking_id, applicant_id })
                if booking_id == "B-001" && applicant_id == "A-002"
        ));
        assert_eq!(*repo.find_by_id("B-001").await.unwrap().unwrap().get_status(), BookingStatus::Approved);
        assert!(notifier.sent().is_empty());
    }

    #[tokio::test]
    async fn declined_booking_cannot_be_cancelled() {
        let repo = repo_with(BookingStatus::Declined);
        let clock = FixedClock(before_start(TimeDelta::days(3)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-001", "A-001", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(matches!(
            result,
            Err(ApplicationError::Booking(BookingError::CannotCancel(BookingStatus::Declined)))
        ));
    }

    #[tokio::test]
    async fn unknown_booking_returns_not_found() {
        let repo = InMemoryBookingRepository::default();
        let clock = FixedClock(before_start(TimeDelta::days(3)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-404", "A-001", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(matches!(result, Err(ApplicationError::BookingNotFound(id)) if id == "B-404"));
    }

    #[tokio::test]
    async fn responsible_can_cancel_any_approved_booking_even_less_than_2_days_before() {
        // Réservation de A-001 à 10h, annulée par le responsable à 9h30 : R6 ne s'applique pas.
        let repo = repo_with(BookingStatus::Approved);
        let clock = FixedClock(event_date().and_time(t(9, 30)));
        let notifier = FakeNotifier::default();

        let result = cancel_booking("B-001", "RESP-001", "Empêchement", &users(), &repo, &clock, &notifier).await;

        assert!(result.is_ok());
        let saved = repo.find_by_id("B-001").await.unwrap().unwrap();
        assert_eq!(*saved.get_status(), BookingStatus::Cancelled);
        assert!(saved.get_rooms().iter().all(|r| r.is_free()));
        assert_eq!(notifier.sent(), vec![Notification::Cancelled("B-001".into())]);
        assert_eq!(saved.get_cancellation().unwrap().cancelled_by, "RESP-001");
    }
}

//! État partagé de l'application : les adaptateurs branchés sur les ports,
//! utilisés à la fois par l'API HTTP et par les contrôles périodiques.

use tokio::sync::{Mutex, MutexGuard};

use crate::{
    application::ports::{
        BookingRepository, Clock, CredentialRepository, Notifier, PasswordHasher, RoomRepository, UserRepository,
    },
    infrastructure::{
        Argon2Hasher, ConsoleNotifier, SystemClock,
        http::TokenService,
        in_memory::{
            InMemoryBookingRepository, InMemoryCredentialRepository, InMemoryRoomRepository, InMemoryUserRepository,
        },
        postgres::{PgBookingRepository, PgCredentialRepository, PgRoomRepository, PgUserRepository},
    },
};

/// Le choix des adaptateurs concrets, regroupé en un seul paramètre de type.
///
/// Les handlers HTTP sont génériques sur `A: Adapters` au lieu de l'être sur cinq types :
/// l'application utilise [`Postgres`] ou [`InMemory`], les tests une horloge figée et un faux notifier.
pub trait Adapters: Send + Sync + 'static {
    type Users: UserRepository + 'static;
    type Rooms: RoomRepository + 'static;
    type Bookings: BookingRepository + 'static;
    type Credentials: CredentialRepository + 'static;
    type Notifier: Notifier + 'static;
    type Clock: Clock + 'static;
    type Hasher: PasswordHasher + 'static;
}

/// Dépôts en mémoire (données perdues à l'arrêt), notifications dans la console, heure système.
pub struct InMemory;

impl Adapters for InMemory {
    type Users = InMemoryUserRepository;
    type Rooms = InMemoryRoomRepository;
    type Bookings = InMemoryBookingRepository;
    type Credentials = InMemoryCredentialRepository;
    type Notifier = ConsoleNotifier;
    type Clock = SystemClock;
    type Hasher = Argon2Hasher;
}

/// Dépôts PostgreSQL, notifications dans la console, heure système.
pub struct Postgres;

impl Adapters for Postgres {
    type Users = PgUserRepository;
    type Rooms = PgRoomRepository;
    type Bookings = PgBookingRepository;
    type Credentials = PgCredentialRepository;
    type Notifier = ConsoleNotifier;
    type Clock = SystemClock;
    type Hasher = Argon2Hasher;
}

/// Ce qui sert à authentifier : identifiants en base, vérification des mots de passe,
/// émission et vérification des jetons.
pub struct Auth<A: Adapters> {
    pub credentials: A::Credentials,
    pub hasher: A::Hasher,
    pub tokens: TokenService,
}

pub struct AppState<A: Adapters> {
    pub users: A::Users,
    pub rooms: A::Rooms,
    pub bookings: A::Bookings,
    pub notifier: A::Notifier,
    pub clock: A::Clock,
    pub auth: Auth<A>,
    writes: Mutex<()>,
}

impl<A: Adapters> AppState<A> {
    pub fn new(
        users: A::Users,
        rooms: A::Rooms,
        bookings: A::Bookings,
        notifier: A::Notifier,
        clock: A::Clock,
        auth: Auth<A>,
    ) -> Self {
        Self { users, rooms, bookings, notifier, clock, auth, writes: Mutex::new(()) }
    }

    /// Verrou à prendre autour de chaque use case qui modifie des réservations.
    ///
    /// Les use cases lisent puis écrivent (ex. `submit_booking` : contrôle des conflits R3
    /// puis enregistrement). Sans ce verrou, deux requêtes simultanées sur le même créneau
    /// pourraient passer le contrôle toutes les deux et être enregistrées toutes les deux.
    /// Sérialiser les écritures est la solution la plus simple, en mémoire comme avec PostgreSQL,
    /// tant qu'une seule instance de l'API tourne. Plusieurs instances sur la même base
    /// demanderaient de déplacer ce contrôle dans la base (transactions, verrous ou contraintes SQL).
    pub async fn lock_writes(&self) -> MutexGuard<'_, ()> {
        self.writes.lock().await
    }
}

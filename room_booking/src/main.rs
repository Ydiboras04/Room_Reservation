//! Point d'entrée : branche les adaptateurs (infrastructure) sur les use cases
//! et démarre l'API HTTP. Aucune logique métier ici.
//!
//! Variables d'environnement :
//! - `DATABASE_URL` : si elle est définie, les données sont dans PostgreSQL (migrations appliquées
//!   au démarrage) ; sinon elles restent en mémoire et sont perdues à l'arrêt ;
//! - `ADDR` : adresse d'écoute (défaut `127.0.0.1:3000`) ;
//! - `CORS_ORIGINS` : origines autorisées à appeler l'API depuis un navigateur, séparées par
//!   des virgules (défaut : le serveur de dev Vite, `http://localhost:5173,http://127.0.0.1:5173`).

use std::{sync::Arc, time::Duration};

use room_booking::{
    domain::{
        room::{Room, RoomType},
        user::{User, UserRole},
    },
    infrastructure::{
        ConsoleNotifier, SystemClock,
        http::{DOCS_PATH, cors_layer, parse_origins, router},
        in_memory::{InMemoryBookingRepository, InMemoryRoomRepository, InMemoryUserRepository},
        postgres::{self, PgBookingRepository, PgRoomRepository, PgUserRepository},
        scheduler::spawn_scheduled_checks,
        state::{Adapters, AppState, InMemory, Postgres},
    },
};
use tokio::net::TcpListener;

/// Fréquence des contrôles périodiques (rappels, expirations, no-shows, fins d'événement).
const SCHEDULED_CHECKS_PERIOD: Duration = Duration::from_secs(60);

const DEFAULT_CORS_ORIGINS: &str = "http://localhost:5173,http://127.0.0.1:5173";

#[tokio::main]
async fn main() {
    match std::env::var("DATABASE_URL") {
        Ok(database_url) => {
            let pool = postgres::connect(&database_url)
                .await
                .unwrap_or_else(|error| panic!("impossible d'ouvrir la base PostgreSQL : {error}"));
            println!("Stockage : PostgreSQL (migrations à jour)");
            serve(AppState::<Postgres>::new(
                PgUserRepository::new(pool.clone()),
                PgRoomRepository::new(pool.clone()),
                PgBookingRepository::new(pool),
                ConsoleNotifier,
                SystemClock,
            ))
            .await;
        }
        Err(_) => {
            println!("Stockage : en mémoire (DATABASE_URL non défini, données perdues à l'arrêt)");
            serve(AppState::<InMemory>::new(
                seed_users(),
                seed_rooms(),
                InMemoryBookingRepository::default(),
                ConsoleNotifier,
                SystemClock,
            ))
            .await;
        }
    }
}

/// Démarre les contrôles périodiques et l'API HTTP, quels que soient les adaptateurs choisis.
async fn serve<A: Adapters>(state: AppState<A>) {
    let state = Arc::new(state);
    spawn_scheduled_checks(state.clone(), SCHEDULED_CHECKS_PERIOD);

    let cors_origins = std::env::var("CORS_ORIGINS").unwrap_or_else(|_| DEFAULT_CORS_ORIGINS.to_string());
    let cors = cors_layer(parse_origins(&cors_origins).unwrap_or_else(|error| panic!("{error}")));

    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|error| panic!("impossible d'écouter sur {addr} : {error}"));
    println!("API de réservation à l'écoute sur http://{addr}");
    println!("CORS autorisé pour : {cors_origins}");
    println!("Documentation : http://{addr}{DOCS_PATH}");

    axum::serve(listener, router(state).layer(cors))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("le serveur HTTP s'est arrêté sur une erreur");
}

/// Ctrl+C en local, SIGTERM quand un orchestrateur (Docker…) arrête le conteneur.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
    println!("\narrêt du serveur");
}

/// Données de départ du mode en mémoire (en PostgreSQL : migration `seed_data`).
fn seed_users() -> InMemoryUserRepository {
    InMemoryUserRepository::with(vec![
        User::new("A-001".into(), "Alice".into(), UserRole::Applicant),
        User::new("A-002".into(), "Bob".into(), UserRole::Applicant),
        User::new("RESP-001".into(), "Responsable".into(), UserRole::Responsible),
    ])
}

fn seed_rooms() -> InMemoryRoomRepository {
    InMemoryRoomRepository::with(vec![
        Room::new("R-101".into(), "Salle 101".into(), 30, RoomType::Standard, true).expect("salle valide"),
        Room::new("R-102".into(), "Salle 102".into(), 20, RoomType::Standard, true).expect("salle valide"),
        Room::new("R-001".into(), "Amphi A".into(), 100, RoomType::Amphi, true).expect("salle valide"),
    ])
}

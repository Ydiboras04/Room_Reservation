//! Documentation OpenAPI, générée depuis le code :
//! - chemins et réponses : attributs `#[utoipa::path]` des handlers ;
//! - schémas JSON : `ToSchema` / `IntoParams` des DTO.
//!
//! Servie par l'API : Swagger UI sur `/docs`, spec brute sur `/api-docs/openapi.json`
//! (utilisable pour générer un client TypeScript côté frontend).

use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::infrastructure::http::handlers;

pub const DOCS_PATH: &str = "/docs";
pub const SPEC_PATH: &str = "/api-docs/openapi.json";

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Room Booking API",
        description = "API de réservation de salles.\n\n\
            **Authentification** : `POST /auth/login` avec un email et un mot de passe renvoie un jeton \
            (valable 8 h) à envoyer dans l'en-tête `Authorization: Bearer <jeton>`. Dans Swagger UI : \
            appelez `/auth/login`, copiez `access_token`, cliquez sur **Authorize** et collez-le.\n\n\
            Comptes de démonstration (mot de passe `demo1234`) : `alice@example.com` et `bob@example.com` \
            (demandeurs), `responsable@example.com` (responsable).\n\n\
            **Erreurs** : corps `{\"error\": \"<code>\", \"message\": \"...\"}`. Le code est stable, \
            le message peut changer : les clients doivent tester `error`.",
    ),
    paths(
        handlers::login,
        handlers::me,
        handlers::list_rooms,
        handlers::room_availability_handler,
        handlers::list_users,
        handlers::list_mine,
        handlers::list_all,
        handlers::submit,
        handlers::show,
        handlers::validate,
        handlers::decline,
        handlers::cancel,
        handlers::check_in,
    ),
    modifiers(&BearerToken),
    tags(
        (name = "Authentification", description = "Connexion par email et mot de passe, jeton JWT"),
        (name = "Salles", description = "Catalogue et disponibilités (public)"),
        (name = "Réservations", description = "Cycle de vie d'une réservation"),
        (name = "Utilisateurs", description = "Réservé au responsable"),
    ),
)]
pub struct ApiDoc;

/// Déclare le jeton JWT comme schéma de sécurité « bearer »
/// (référencé par `security(("bearer" = []))` dans les handlers).
struct BearerToken;

impl Modify for BearerToken {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("Jeton renvoyé par `POST /auth/login` (champ `access_token`)."))
                    .build(),
            ),
        );
    }
}

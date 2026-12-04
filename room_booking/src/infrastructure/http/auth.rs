//! Authentification par jeton JWT.
//!
//! 1. `POST /auth/login` vérifie l'email et le mot de passe (use case `authenticate`) et renvoie
//!    un jeton signé (HS256) qui contient l'id de l'utilisateur et sa date d'expiration.
//! 2. Le client l'envoie ensuite dans l'en-tête `Authorization: Bearer <jeton>`.
//! 3. L'extracteur [`CurrentUser`] vérifie la signature et l'expiration, puis donne l'id aux
//!    handlers. Les use cases chargent toujours l'utilisateur : un compte supprimé est refusé
//!    (`unknown_user`) même avec un jeton encore valide.
//!
//! Sans état côté serveur : rien n'est stocké, un jeton reste valable jusqu'à son expiration
//! (la déconnexion consiste, côté client, à l'oublier).

use std::{sync::Arc, time::Duration};

use axum::{
    extract::FromRequestParts,
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
};
use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp};
use serde::{Deserialize, Serialize};

use crate::infrastructure::{
    http::error::ApiError,
    state::{Adapters, AppState},
};

/// Durée de validité d'un jeton : une journée de travail.
pub const TOKEN_TTL: Duration = Duration::from_secs(8 * 3600);

/// Taille minimale du secret de signature (256 bits, comme la sortie de HS256).
pub const MIN_SECRET_BYTES: usize = 32;

/// Contenu du jeton (« claims »). Volontairement minimal : le rôle et le nom sont relus
/// en base à chaque requête, un changement de rôle s'applique donc tout de suite.
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    /// Id de l'utilisateur (« subject »).
    sub: String,
    /// Émis à (secondes Unix).
    iat: u64,
    /// Expire à (secondes Unix).
    exp: u64,
}

/// Jeton émis à la connexion.
#[derive(Debug, Clone)]
pub struct IssuedToken {
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

/// Signe et vérifie les jetons avec un secret partagé (HS256).
pub struct TokenService {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
    ttl: Duration,
}

impl TokenService {
    /// Le secret doit faire au moins [`MIN_SECRET_BYTES`] octets.
    pub fn new(secret: &[u8], ttl: Duration) -> Result<Self, String> {
        if secret.len() < MIN_SECRET_BYTES {
            return Err(format!("secret JWT trop court : {MIN_SECRET_BYTES} octets minimum, {} fournis", secret.len()));
        }
        let encoding = EncodingKey::from_secret(secret).map_err(|e| e.to_string())?;
        let decoding = DecodingKey::from_secret(secret).map_err(|e| e.to_string())?;
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 30; // tolérance (secondes) sur les horloges
        Ok(Self { encoding, decoding, validation, ttl })
    }

    /// Secret aléatoire, tiré au démarrage : les jetons ne survivent pas à un redémarrage.
    /// Pratique en développement ; en production, fixer `JWT_SECRET`.
    pub fn with_random_secret(ttl: Duration) -> Self {
        let secret: Vec<u8> = (0..2).flat_map(|_| uuid::Uuid::new_v4().into_bytes()).collect();
        Self::new(&secret, ttl).expect("secret aléatoire de 32 octets")
    }

    pub fn issue(&self, user_id: &str) -> IssuedToken {
        let now = get_current_timestamp();
        let exp = now + self.ttl.as_secs();
        let claims = Claims { sub: user_id.to_string(), iat: now, exp };
        let token = encode(&Header::new(Algorithm::HS256), &claims, &self.encoding).expect("signature HS256 impossible");
        let expires_at = DateTime::from_timestamp(exp as i64, 0).unwrap_or(DateTime::<Utc>::MAX_UTC);
        IssuedToken { token, expires_at }
    }

    /// Id de l'utilisateur si le jeton est authentique et pas expiré.
    pub fn verify(&self, token: &str) -> Option<String> {
        decode::<Claims>(token, &self.decoding, &self.validation).ok().map(|data| data.claims.sub)
    }
}

/// Id de l'utilisateur authentifié qui fait la requête (jeton vérifié).
pub struct CurrentUser(pub String);

impl<A: Adapters> FromRequestParts<Arc<AppState<A>>> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &Arc<AppState<A>>) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNAUTHORIZED,
                    "missing_token",
                    "connexion requise : en-tête « Authorization: Bearer <jeton> » manquant",
                )
            })?;

        state.auth.tokens.verify(token).map(CurrentUser).ok_or_else(|| {
            ApiError::new(StatusCode::UNAUTHORIZED, "invalid_token", "jeton invalide ou expiré : reconnectez-vous")
        })
    }
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{EncodingKey, Header, encode, get_current_timestamp};

    use super::{Claims, TOKEN_TTL, TokenService};

    const SECRET: &[u8] = b"un secret de test assez long pour HS256 !";

    #[test]
    fn issued_token_is_verified() {
        let tokens = TokenService::new(SECRET, TOKEN_TTL).unwrap();
        let issued = tokens.issue("A-001");

        assert_eq!(tokens.verify(&issued.token).as_deref(), Some("A-001"));
        assert!(issued.expires_at > chrono::Utc::now() + chrono::TimeDelta::hours(7));
    }

    #[test]
    fn token_signed_with_another_secret_is_rejected() {
        let other = TokenService::new(b"un autre secret, lui aussi assez long !!", TOKEN_TTL).unwrap();
        let token = other.issue("RESP-001").token;

        assert!(TokenService::new(SECRET, TOKEN_TTL).unwrap().verify(&token).is_none());
    }

    #[test]
    fn tampered_or_garbage_token_is_rejected() {
        let tokens = TokenService::new(SECRET, TOKEN_TTL).unwrap();
        let token = tokens.issue("A-001").token;
        let tampered = format!("{}x", token);

        assert!(tokens.verify(&tampered).is_none());
        assert!(tokens.verify("pas-un-jeton").is_none());
    }

    #[test]
    fn expired_token_is_rejected() {
        // Jeton correctement signé mais expiré depuis une heure (bien au-delà de la tolérance).
        let past = get_current_timestamp() - 3600;
        let claims = Claims { sub: "A-001".into(), iat: past - 60, exp: past };
        let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(SECRET).unwrap()).unwrap();

        assert!(TokenService::new(SECRET, TOKEN_TTL).unwrap().verify(&token).is_none());
    }

    #[test]
    fn short_secret_is_refused() {
        assert!(TokenService::new(b"trop court", TOKEN_TTL).is_err());
    }
}

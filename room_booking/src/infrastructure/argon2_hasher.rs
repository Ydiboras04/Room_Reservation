//! Mots de passe hachés avec Argon2id (paramètres recommandés par la crate, sel aléatoire).
//! L'empreinte est une chaîne PHC (`$argon2id$v=19$m=…,t=…,p=…$<sel>$<hash>`) qui contient
//! ses propres paramètres : on peut les durcir plus tard sans invalider les anciennes.

use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};

use crate::application::ports::PasswordHasher;

/// Empreinte utilisée quand l'email est inconnu : on vérifie quand même un mot de passe,
/// pour que la réponse prenne autant de temps qu'avec un compte existant.
static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| hash_password("mot de passe factice"));

/// Calcule l'empreinte d'un mot de passe (pour créer un compte en base, voir `hash-password`).
pub fn hash_password(password: &str) -> String {
    Argon2::default()
        .hash_password(password.as_bytes())
        .expect("hachage Argon2 (paramètres par défaut) impossible")
        .to_string()
}

fn matches(password: &str, hash: &str) -> bool {
    // Empreinte illisible (base modifiée à la main…) : on refuse, sans paniquer.
    PasswordHash::new(hash)
        .is_ok_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Argon2Hasher;

impl PasswordHasher for Argon2Hasher {
    async fn verify(&self, password: &str, hash: Option<&str>) -> bool {
        let password = password.to_string();
        let hash = hash.map(String::from);
        // Argon2 occupe le processeur quelques dizaines de ms : hors des threads async.
        tokio::task::spawn_blocking(move || match hash {
            Some(hash) => matches(&password, &hash),
            None => {
                let _ = matches(&password, &DUMMY_HASH);
                false
            }
        })
        .await
        .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::{Argon2Hasher, hash_password};
    use crate::application::ports::PasswordHasher;

    #[tokio::test]
    async fn verifies_its_own_hashes() {
        let hash = hash_password("demo1234");

        assert!(hash.starts_with("$argon2id$"));
        assert!(Argon2Hasher.verify("demo1234", Some(&hash)).await);
        assert!(!Argon2Hasher.verify("demo12345", Some(&hash)).await);
    }

    #[tokio::test]
    async fn same_password_gives_different_hashes() {
        assert_ne!(hash_password("demo1234"), hash_password("demo1234"));
    }

    #[tokio::test]
    async fn missing_or_garbage_hash_is_refused() {
        assert!(!Argon2Hasher.verify("demo1234", None).await);
        assert!(!Argon2Hasher.verify("demo1234", Some("pas une empreinte")).await);
    }
}

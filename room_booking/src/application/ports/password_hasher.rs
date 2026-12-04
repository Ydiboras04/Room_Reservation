/// Vérification des mots de passe (Argon2 dans l'infrastructure).
///
/// Asynchrone : un bon algorithme est volontairement lent (des dizaines de millisecondes),
/// l'implémentation le fait tourner hors des threads qui servent les requêtes.
pub trait PasswordHasher: Send + Sync {
    /// `true` si `password` correspond à l'empreinte `hash`.
    ///
    /// Avec `hash = None` (email inconnu), fait quand même un calcul de même durée puis
    /// renvoie `false` : sinon le temps de réponse révélerait quels emails ont un compte.
    fn verify(&self, password: &str, hash: Option<&str>) -> impl Future<Output = bool> + Send;
}

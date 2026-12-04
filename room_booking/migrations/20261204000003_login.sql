-- Connexion par email et mot de passe.
--
-- Les comptes sont créés en base (pas d'inscription). Pour en créer un :
--   1. empreinte du mot de passe :  echo -n 'mot de passe' | cargo run -q -- hash-password
--   2. INSERT INTO users (id, name, role, email, password_hash)
--      VALUES ('A-003', 'Chloé', 'applicant', 'chloe@example.com', '$argon2id$...');
--
-- Un utilisateur sans email ni empreinte existe mais ne peut pas se connecter.

ALTER TABLE users
    ADD COLUMN email         TEXT,
    ADD COLUMN password_hash TEXT,
    ADD CONSTRAINT users_login_complete CHECK ((email IS NULL) = (password_hash IS NULL));

-- Un email ne sert qu'à un compte, sans tenir compte de la casse.
CREATE UNIQUE INDEX users_email_key ON users (lower(email));

-- Comptes de démonstration : mot de passe « demo1234 » (empreintes Argon2id, sels différents).
-- À changer ou supprimer avant toute mise en production.
UPDATE users SET email = 'alice@example.com',
    password_hash = '$argon2id$v=19$m=19456,t=2,p=1$9fKdYvB2U6/4LiCqbb5X7Q$5YPgaBgXZ0ew8AQ7i16ofWxN7eWLY7nZEllozCesCy0'
    WHERE id = 'A-001';
UPDATE users SET email = 'bob@example.com',
    password_hash = '$argon2id$v=19$m=19456,t=2,p=1$OerX00sCxGHUU3hNoOutow$PKqZMPQyYsYVR0/dM6kpNgtCjMtXjtlnxjDcg5UMt24'
    WHERE id = 'A-002';
UPDATE users SET email = 'responsable@example.com',
    password_hash = '$argon2id$v=19$m=19456,t=2,p=1$lzmSPH7G2VPS/y7c7p/yYQ$AYDF7J6eb/Vi0FVCK8v0vTcF58rxeVeWaQ4HC/0ufP0'
    WHERE id = 'RESP-001';

-- Schéma initial : utilisateurs, salles, réservations.
-- Appliqué automatiquement par l'API au démarrage (sqlx::migrate!).
-- Ne jamais modifier une migration déjà appliquée : en ajouter une nouvelle.

CREATE TABLE users (
    id   TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('applicant', 'responsible'))
);

CREATE TABLE rooms (
    id       TEXT PRIMARY KEY,
    name     TEXT NOT NULL,
    capacity SMALLINT NOT NULL CHECK (capacity BETWEEN 1 AND 255),
    kind     TEXT NOT NULL CHECK (kind IN ('standard', 'amphi')),
    is_free  BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE bookings (
    id                  TEXT PRIMARY KEY,
    applicant_id        TEXT NOT NULL REFERENCES users (id),
    status              TEXT NOT NULL
                        CHECK (status IN ('requested', 'approved', 'declined', 'cancelled', 'no_show')),
    participants        SMALLINT NOT NULL CHECK (participants BETWEEN 0 AND 255),
    event_date          DATE NOT NULL,
    event_start         TIME NOT NULL,
    event_end           TIME NOT NULL,
    expired             BOOLEAN NOT NULL DEFAULT FALSE,
    checked_in          BOOLEAN NOT NULL DEFAULT FALSE,
    reminder_sent       BOOLEAN NOT NULL DEFAULT FALSE,
    -- Heure locale, comme l'horloge de l'application (NaiveDateTime).
    requested_at        TIMESTAMP NOT NULL,
    reason              TEXT NOT NULL,
    -- Renseignés ensemble quand la réservation est annulée (R6).
    cancelled_by        TEXT REFERENCES users (id),
    cancellation_reason TEXT,

    CHECK (event_start < event_end),
    CHECK ((cancelled_by IS NULL) = (cancellation_reason IS NULL))
);

CREATE INDEX bookings_event_date_idx ON bookings (event_date);
CREATE INDEX bookings_applicant_idx  ON bookings (applicant_id);
CREATE INDEX bookings_status_idx     ON bookings (status);

-- Salles d'une réservation, dans l'ordre choisi par le demandeur.
-- `is_free` : disponibilité de la salle pour cette réservation
-- (occupée à l'approbation, libérée à l'annulation, au refus, au no-show ou à la fin).
CREATE TABLE booking_rooms (
    booking_id TEXT NOT NULL REFERENCES bookings (id) ON DELETE CASCADE,
    room_id    TEXT NOT NULL REFERENCES rooms (id),
    position   SMALLINT NOT NULL,
    is_free    BOOLEAN NOT NULL,
    PRIMARY KEY (booking_id, room_id)
);

CREATE INDEX booking_rooms_room_idx ON booking_rooms (room_id);

# Room Reservation

A room booking API written in Rust. Users ask for one or more rooms for an event. The system checks the booking rules, finds conflicts and suggests free slots. Standard rooms are confirmed at once. Amphitheatres must be approved by a responsible user. A background task sends reminders, expires unanswered requests and frees rooms when nobody shows up.

The business process is modelled in BPMN ([`reservation-salles-bpmn.drawio`](reservation-salles-bpmn.drawio)). The code follows that diagram step by step.

## Features

- **Submit a booking**: one or more rooms, a date, a time slot, a number of participants and a reason (required, 500 characters max).
- **Rule checks** (R1 to R6, listed below), with clear error codes.
- **Conflict detection**: if the slot is taken, the API suggests other free slots on the same day.
- **Approval flow**: standard rooms are confirmed automatically. Amphitheatres wait for a responsible user to approve or decline them.
- **Cancellation** by the person who booked, up to 2 hours before the start.
- **Check-in** at the room, from 15 minutes before the start of the event up to 15 minutes after.
- **Automatic checks**, run every minute:
  - a reminder 1 hour before the start
  - a request expires after 24 hours without an answer
  - no check-in within 15 minutes counts as a no-show and frees the room
  - rooms are freed when the event ends
- **Room availability**: the taken slots of a room for a given day, so a client can draw a calendar.
- **Interactive API docs** with Swagger UI.

## Business rules

| Rule | Meaning | Example that fails |
|------|---------|--------------------|
| **R1**: valid slot | Between 07:00 and 19:00, lasting 30 min to 4 h, in 30-minute steps | 08:00–08:45; 06:30–08:00; 08:00–13:00 |
| **R2**: capacity | Participants ≤ total capacity of the booked rooms | 40 people in a 30-seat room |
| **R3**: no conflict | The slot must not overlap a pending or approved booking | 09:30–10:30 when 08:00–10:00 is taken |
| **R4**: lead time | Book at least 24 h and at most 30 days ahead | Monday 15:00 for Tuesday 10:00 (19 h ahead) |
| **R5**: approval | Standard room → confirmed at once; amphitheatre → a responsible user decides | Never fails: it only picks the path |
| **R6**: cancellation | Always with a reason. The applicant cancels up to 2 days (48 h) before the start. A responsible user can cancel any pending or approved booking at any time, even an automatically approved one | Applicant cancels on Monday 11:00 a booking that starts on Wednesday 10:00 (47 h ahead) |

The full table, with each rule's place in the BPMN diagram, is in [`regle_metiers.txt`](regle_metiers.txt).

## Architecture

The project follows a clean / hexagonal architecture ("ports and adapters"). Dependencies point inward only. The domain knows nothing about HTTP, storage or async.

```
┌────────────────────────────────────────────────────────────┐
│ infrastructure   axum HTTP API · in-memory repositories ·  │
│                  console notifier · system clock ·         │
│                  scheduler · Swagger UI                    │
│   ┌────────────────────────────────────────────────────┐   │
│   │ application  use cases (submit, validate, cancel…) │   │
│   │              ports: traits the infrastructure      │   │
│   │              implements (repositories, notifier,   │   │
│   │              clock)                                │   │
│   │   ┌────────────────────────────────────────────┐   │   │
│   │   │ domain   entities and rules R1–R6           │   │   │
│   │   │          (Booking, Room, User, System)      │   │   │
│   │   └────────────────────────────────────────────┘   │   │
│   └────────────────────────────────────────────────────┘   │
└────────────────────────────────────────────────────────────┘
```

- **Domain** (`src/domain`): pure Rust. Holds the booking rules and state changes. No serde, no async.
- **Application** (`src/application`):
  - **Use cases**: one file per action. Each loads data through the ports, lets the domain decide, then saves and sends notifications.
  - **Ports**: async traits such as `BookingRepository` and `Notifier`.
- **Infrastructure** (`src/infrastructure`): the concrete adapters.
  - **Storage**: PostgreSQL (sqlx) when `DATABASE_URL` is set, otherwise in memory. Both implement the same ports.
  - **Also**: console notifications, the system clock and the axum HTTP API.
  - **Later**: an email sender can replace the console without touching the domain or the use cases.

## Project layout

```
.
├── README.md
├── docker-compose.yml             PostgreSQL for development
├── .env.example                   database settings (copy to .env)
├── .github/workflows/             CI/CD: backend.yml, frontend.yml
├── regle_metiers.txt              business rules R1–R6
├── reservation-salles-bpmn.drawio BPMN process diagram
└── room_booking/                  Rust crate
    ├── Cargo.toml
    ├── Dockerfile                 API image
    ├── migrations/                SQL schema + starting data (applied at startup)
    ├── postman/                   Postman collection (end-to-end scenario)
    └── src/
        ├── main.rs                wiring + server start
        ├── domain/                entities and business rules
        ├── application/
        │   ├── ports/             traits implemented by the infrastructure
        │   └── use_cases/         one file per use case
        └── infrastructure/
            ├── http/              router, handlers, DTOs, errors, CORS, OpenAPI
            ├── in_memory/         in-memory repositories
            ├── postgres/          PostgreSQL repositories (sqlx)
            ├── scheduler.rs       periodic checks
            └── state.rs           shared state + adapter selection
```

## Getting started

**Requirements:** Rust 1.88 or newer (edition 2024).

```bash
cd room_booking
cargo run
```

The API listens on `http://127.0.0.1:3000`. Open **http://127.0.0.1:3000/docs** for Swagger UI.

Without `DATABASE_URL`, data stays in memory and is lost on restart. To keep it, use PostgreSQL (next section).

### Database (PostgreSQL with Docker)

**Requirements:** Docker with Compose.

```bash
docker compose up -d     # from the repository root: starts PostgreSQL 17 on 127.0.0.1:5433
cd room_booking
cargo run                # DATABASE_URL comes from .env (otherwise set it in the shell)
```

- **Schema**: the API applies the SQL files in [`room_booking/migrations`](room_booking/migrations) at startup. Never edit a migration that has already run: add a new one.
- **Starting data**: the same users and rooms as in memory, added by a migration.
- **Port 5433**: so it does not clash with a PostgreSQL already installed on 5432.
- **Credentials**: set in `.env` (see [Configuration](#configuration)).
- **Stop it**: `docker compose down` keeps the data. `docker compose down -v` deletes it.

Tables: `users`, `rooms`, `bookings` and `booking_rooms` (the rooms of each booking, in order).

### Configuration

For local development, copy [`.env.example`](.env.example) to `.env` at the repository root and set a real `JWT_SECRET` (`openssl rand -base64 48`). Both `docker compose` and the API (`cargo run`, from any folder of the project) read it. `.env` is ignored by git. A variable already set in the shell wins over the file.

```bash
cp .env.example .env
sed -i "s|^JWT_SECRET=.*|JWT_SECRET=$(openssl rand -base64 48)|" .env
docker compose up -d && cd room_booking && cargo run   # PostgreSQL, stable login tokens
```

| Variable | Default | Purpose |
|----------|---------|---------|
| `DATABASE_URL` | *(unset)* | PostgreSQL URL. Unset: in-memory storage |
| `JWT_SECRET` | *(random)* | Secret that signs the login tokens, 32 characters or more. Unset: a random secret at each start, so everyone must log in again after a restart. **Set it in production** |
| `ADDR` | `127.0.0.1:3000` | Address the server listens on |
| `CORS_ORIGINS` | `http://localhost:5173,http://127.0.0.1:5173` | Browser origins allowed to call the API (comma-separated) |

### Starting data

Both storage modes start with these accounts and rooms. In memory, everything is reset on restart. The demo password is **`demo1234`** for every account: change it or remove these accounts before going to production.

| Account (email) | User | Rooms |
|-----------------|------|-------|
| `alice@example.com` | `A-001` Alice (applicant) | `R-101` Salle 101: standard, 30 seats |
| `bob@example.com` | `A-002` Bob (applicant) | `R-102` Salle 102: standard, 20 seats |
| `responsable@example.com` | `RESP-001` (responsible) | `R-001` Amphi A: amphitheatre, 100 seats |

### Creating an account

There is no sign-up page: accounts are created in the database. Hash the password, then insert the user:

```bash
echo -n 'a strong password' | cargo run -q -- hash-password
# $argon2id$v=19$m=19456,t=2,p=1$...
```

```sql
INSERT INTO users (id, name, role, email, password_hash)
VALUES ('A-003', 'Chloé', 'applicant', 'chloe@example.com', '$argon2id$v=19$...');
```

`role` is `applicant` or `responsible`. Emails are unique, whatever their case.

## Using the API

**Log in** with an email and a password. The API returns a token (JWT), valid for 8 hours:

```bash
curl -X POST http://127.0.0.1:3000/auth/login -H 'Content-Type: application/json' \
  -d '{"email":"alice@example.com","password":"demo1234"}'
# {"access_token":"eyJ...","token_type":"Bearer","expires_at":"...","user":{"id":"A-001",...}}
```

Then send the token in the **`Authorization: Bearer`** header. In Swagger UI, call `/auth/login`, copy `access_token`, click **Authorize** and paste it.

```bash
TOKEN=eyJ...   # the access_token above
curl -X POST http://127.0.0.1:3000/bookings \
  -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"room_ids":["R-101"],"participants":20,"event_date":"2026-12-01","event_start":"10:00","event_end":"11:00","reason":"Soutenance de projet"}'
```

Replace `event_date` with a day between 1 and 30 days from now. Otherwise rule R4 rejects the request.

| Method | Path | Who |
|--------|------|-----|
| GET | `/rooms` | anyone |
| GET | `/rooms/{id}/availability?date=YYYY-MM-DD` | anyone |
| POST | `/auth/login` (body: `{"email": "...", "password": "..."}`) | anyone |
| GET | `/auth/me` | any user |
| GET | `/users` | responsible |
| POST | `/bookings` | applicant |
| GET | `/bookings/mine` | any user |
| GET | `/bookings?status=requested` | responsible |
| GET | `/bookings/{id}` | the booking's applicant, or a responsible |
| POST | `/bookings/{id}/validate` | responsible |
| POST | `/bookings/{id}/decline` | responsible |
| POST | `/bookings/{id}/cancel` (body: `{"reason": "..."}`) | the booking's applicant (R6), or a responsible user (any booking, any time) |
| POST | `/bookings/{id}/check-in` | the booking's applicant |

**Errors** all use the same body:

```json
{ "error": "slot_unavailable", "message": "...", "alternatives": [{ "start": "11:00:00", "end": "12:00:00" }] }
```

`error` is a stable code that clients should test. `message` is readable text and may change. `alternatives` only appears for `slot_unavailable`.

**Status codes:**

| Code | Meaning | Error codes |
|------|---------|-------------|
| 401 | not logged in | `invalid_credentials` (wrong email or password), `missing_token`, `invalid_token` (bad or expired token), `unknown_user` (account deleted) |
| 403 | not allowed | |
| 404 | not found | |
| 409 | the current state forbids it | `slot_unavailable`, `cancellation_too_late` |
| 422 | invalid request | `capacity_exceeded` |
| 500 | storage failure | |

Swagger UI lists every endpoint with its full set of error codes. The raw OpenAPI spec is at `/api-docs/openapi.json`.

## Tests

```bash
cd room_booking
cargo test
```

The tests cover:

- **Business rules**: every rule and state change in the domain.
- **Use cases**: each one runs against in-memory repositories, a fixed clock and a fake notifier.
- **HTTP API**: every endpoint, the error format, CORS, and a check that the API docs match the real routes.

**PostgreSQL repositories:** these tests run only when `TEST_DATABASE_URL` is set, so `cargo test` works without Docker. The CI always runs them.

```bash
docker compose up -d
TEST_DATABASE_URL=postgres://room_booking:room_booking@127.0.0.1:5433/room_booking cargo test
```

**Postman:** an end-to-end scenario runs against a live server. It can be re-run because it cleans up after itself.

```bash
cargo run    # in another terminal
postman collection run postman/room_booking.postman_collection.json
```

## CI/CD

GitHub Actions, one workflow per application. Each runs only when its own files change.

| Workflow | On pull request | On push to `main` |
|----------|-----------------|-------------------|
| [`backend.yml`](.github/workflows/backend.yml) | clippy, tests (with a PostgreSQL service), Docker build | same, then publishes `ghcr.io/<owner>/room-booking-api` |
| [`frontend.yml`](.github/workflows/frontend.yml) | oxlint, type check and Vite build, Docker build | same, then publishes `ghcr.io/<owner>/room-booking-web` |

- **Image tags**: `latest` and `sha-<commit>`.
- **API image**: listens on port 3000. Set `DATABASE_URL`, `JWT_SECRET` and `CORS_ORIGINS`.
- **Frontend image**: nginx on port 80. The API URL is fixed at build time from the repository variable `VITE_API_URL` (default `http://127.0.0.1:3000`).

```bash
docker run -p 3000:3000 -e DATABASE_URL=postgres://... ghcr.io/<owner>/room-booking-api
docker run -p 8080:80 ghcr.io/<owner>/room-booking-web
```

## Roadmap

- [x] Frontend (React + TypeScript)
- [x] PostgreSQL database instead of in-memory storage
- [x] CI/CD (GitHub Actions, images on GHCR)
- [x] Real login (email + password, JWT), replacing the `X-User-Id` header
- [ ] Email notifications instead of console output
- [ ] Pagination for the booking lists

## License

[MIT](LICENSE) © 2026 Nomeny Mitia ANDRIAMAHEVA

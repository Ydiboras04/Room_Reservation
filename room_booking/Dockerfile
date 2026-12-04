# Image de l'API (publiée sur GHCR par la CI).
#   docker build -t room-booking-api room_booking
#   docker run -p 3000:3000 -e DATABASE_URL=postgres://... room-booking-api
# Sans DATABASE_URL, l'API tourne avec les données en mémoire.

# ---- build ----
FROM rust:1-slim-trixie AS build
WORKDIR /app

# Dépendances d'abord, dans une couche à part : elles ne sont recompilées
# que si Cargo.toml / Cargo.lock changent.
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY migrations ./migrations
COPY src ./src
# `touch` : le binaire factice ci-dessus est plus récent que les sources copiées.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# ---- runtime ----
FROM debian:trixie-slim
RUN useradd --system --uid 10001 app
COPY --from=build /app/target/release/room_booking /usr/local/bin/room_booking

USER app
ENV ADDR=0.0.0.0:3000
EXPOSE 3000
CMD ["room_booking"]

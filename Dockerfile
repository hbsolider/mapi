# Multi-stage build: compile then run (https://rocket.rs/guide/v0.5/deploying/#containerization)
ARG pkg=mapi

# -----------------------------------------------------------------------------
# Build stage
# -----------------------------------------------------------------------------
FROM docker.io/rust:1-slim-bookworm AS build

ARG pkg
WORKDIR /build

COPY . .

RUN --mount=type=cache,target=/build/target \
    --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    set -eux; \
    cargo build --release; \
    objcopy --compress-debug-sections "target/release/${pkg}" ./main

# -----------------------------------------------------------------------------
# Runtime stage
# -----------------------------------------------------------------------------
FROM docker.io/debian:bookworm-slim

ARG pkg
WORKDIR /app

# SQLite DB and env (mount a volume at /app/data to persist)
ENV ROCKET_ADDRESS=0.0.0.0
ENV ROCKET_PORT=8080
ENV DATABASE_URL=/app/data/mapi.db

RUN mkdir -p /app/data

COPY --from=build /build/main ./
COPY --from=build /build/Rocket.toml ./

# Optional: run as non-root (uncomment and set USER in CMD if desired)
# RUN useradd -m -u 1000 app && chown -R app:app /app
# USER app

EXPOSE 8080

CMD ["./main"]

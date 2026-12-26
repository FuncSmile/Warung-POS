# Stage 1: Build both warungpos-api and warungpos-worker binaries
FROM rust:1-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY src ./src

RUN cargo build --release --bins

# Stage 2: Minimal patched runtime image
FROM debian:bookworm-slim

RUN apt-get update && apt-get upgrade -y --no-install-recommends \
    && apt-get install -y --no-install-recommends \
    ca-certificates curl tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 10001 warungpos

WORKDIR /app
COPY --from=builder /app/target/release/warungpos-api /usr/local/bin/warungpos-api
COPY --from=builder /app/target/release/warungpos-worker /usr/local/bin/warungpos-worker
COPY migrations ./migrations

RUN mkdir -p /app/uploads /app/releases && chown -R warungpos:warungpos /app
USER warungpos

EXPOSE 8080
CMD ["warungpos-api"]

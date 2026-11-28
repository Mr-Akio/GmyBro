# Multi-stage Dockerfile for GmyBro Rust API (Render Free Web Service)
FROM rust:slim-bookworm AS builder

WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release --locked || true
RUN rm -rf src

# Build real application
COPY migrations ./migrations
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/gmybro-api /usr/local/bin/gmybro-api

ENV PORT=8080
EXPOSE 8080

CMD ["gmybro-api"]

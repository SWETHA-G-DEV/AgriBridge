# Stage 1: Build Rust application
FROM rust:1.93-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN cargo build --release -p agribridge-server

# Stage 2: Runtime image
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/agribridge-server /app/agribridge-server
COPY web /app/web

ENV FRONTEND_DIR=/app/web

EXPOSE 3000

CMD ["/app/agribridge-server"]

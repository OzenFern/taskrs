# syntax=docker/dockerfile:1

# ---------- builder ----------
FROM rust:1-bookworm AS builder
WORKDIR /app

# Cache dependency compilation: build a dummy crate first so `cargo build`
# only recompiles the real sources when they change.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

# Copy the real sources. migrations/ must be present because
# sqlx::migrate!("./migrations") embeds them into the binary at compile time.
COPY src ./src
COPY migrations ./migrations
RUN touch src/main.rs && cargo build --release --locked

# ---------- runtime ----------
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app

WORKDIR /app
# tracing-appender writes JSON logs to ./logs/app.jsonl
RUN mkdir -p /app/logs && chown -R app:app /app

COPY --from=builder /app/target/release/taskrs /usr/local/bin/taskrs

USER app
EXPOSE 3000

# POSTGRES_URL, SECURE and RUST_LOG are provided via the environment
CMD ["taskrs"]

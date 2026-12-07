# taskrs

A small task-management REST API written in **Rust** with [Axum](https://github.com/tokio-rs/axum), backed by
**PostgreSQL** via [SQLx](https://github.com/launchbadge/sqlx). Sessions are stored server-side in Postgres
(`tower-sessions`), and passwords are hashed with Argon2.

## Features

- User registration & login with cookie-based sessions
- Per-user tasks (create, list with filters/pagination, get, update, delete)
- Health & readiness probes (`/health`, `/health/live`, `/health/ready`)
- Structured JSON request logging to `logs/app.jsonl` + terminal traces
- Graceful shutdown on `Ctrl+C` / `SIGTERM`

## Tech stack

|           |                                |
|-----------|--------------------------------|
| Framework | axum 0.8                       |
| Database  | PostgreSQL 19 (SQLx 0.9)       |
| Sessions  | tower-sessions + PostgresStore |
| Passwords | argon2                         |
| Tracing   | tracing + tracing-subscriber   |

## Quick start

### 1. Configure environment

```sh
cp .env.example .env
# edit .env (defaults work out of the box with docker-compose)
```

### 2. Start Postgres

```sh
docker compose up -d
```

### 3. Run the server

```sh
cargo run
```

The API listens on `http://localhost:3000`. Migrations run automatically on startup via `sqlx::migrate!()`.

### Run everything with Docker

`docker-compose.yml` now includes an `app` service that builds the `Dockerfile`
and waits for Postgres to be healthy before starting:

```sh
docker compose up -d --build
```

This starts both `taskrs-postgres` and `taskrs-app`. The app container gets its
`POSTGRES_URL` automatically (pointing at the `postgres` service inside the
compose network — no `localhost`), and is published on `${APP_PORT:-3000}`.

Other useful commands:

```sh
docker compose logs -f app      # follow app logs
docker compose down             # stop everything (data persists in the volume)
docker compose down -v          # stop and delete the database volume
docker build -t taskrs .        # build the image only
```

The image is multi-stage (`rust:bookworm` builder → `debian:bookworm-slim`
runtime), runs as a non-root user, and has migrations embedded at compile time.

## Configuration

See `.env.example`:

| Variable                                              | Description                                                              |
|-------------------------------------------------------|--------------------------------------------------------------------------|
| `POSTGRES_DB` / `POSTGRES_USER` / `POSTGRES_PASSWORD` | Database credentials                                                     |
| `POSTGRES_PORT`                                       | Postgres port (default 5432)                                             |
| `POSTGRES_URL`                                        | Full connection URL used by the app                                      |
| `SECURE`                                              | Set to `true` in production so the session cookie gets the `Secure` flag |
| `APP_PORT`                                            | Host port the app is published on (compose only, default 3000)           |
| `RUST_LOG`                                            | `tracing` filter, e.g. `debug,sqlx=info` (compose only)                  |

## API overview

Base URL: `http://localhost:3000`

| Method | Path             | Auth | Description                                        |
|--------|------------------|------|----------------------------------------------------|
| GET    | `/`              | —    | Welcome message                                    |
| GET    | `/health`        | —    | "healthy"                                          |
| GET    | `/health/live`   | —    | Liveness + uptime                                  |
| GET    | `/health/ready`  | —    | Readiness (checks DB)                              |
| POST   | `/auth/register` | —    | Register user, sets session cookie                 |
| POST   | `/auth/login`    | —    | Login, sets session cookie                         |
| GET    | `/tasks`         | ✅   | List tasks (`done`, `descending`, `page`, `limit`) |
| POST   | `/tasks`         | ✅   | Create a task                                      |
| GET    | `/tasks/{id}`    | ✅   | Get one task                                       |
| PATCH  | `/tasks/{id}`    | ✅   | Update `name` and/or `done`                        |
| DELETE | `/tasks/{id}`    | ✅   | Delete a task                                      |

See **`requests.http`** in the project root for runnable examples (JetBrains Http Client / IDE "HTTP Request" files).

### Examples

```sh
# Register (also logs you in via cookie)
curl -c cookies.txt -X POST http://localhost:3000/auth/register \
  -H 'Content-Type: application/json' \
  -d '{"email":"me@example.com","password":"mySecurePassword1"}'

# Create a task
curl -b cookies.txt -X POST http://localhost:3000/tasks \
  -H 'Content-Type: application/json' \
  -d '{"name":"Write README"}'

# List unfinished tasks
curl -b cookies.txt 'http://localhost:3000/tasks?done=false&limit=10'
```

## Data model

- `users(id UUID, email UNIQUE, password_hash, created_at)`
- `user_tasks(id BIGSERIAL, name VARCHAR(255), done BOOL, user_id → users ON DELETE CASCADE)`

Tasks are always scoped to the authenticated user; queries filter on `user_id`.

## Validation rules

- `email` must contain `@`, max 254 chars; `password` must be 12–1024 chars
- Task `name` is required (non-empty after trim), max 255 chars
- `limit` clamped to 1–100 (default 50); `page` defaults to 1

## Errors

Errors return `{ "error": "<message>" }` with the appropriate status code (`400`, `401`, `404`, `409`, `500`, `503` for
failed readiness checks).

## Project layout

```
src/
├── main.rs          # entrypoint, session store, listener
├── app.rs           # router assembly, tracing init
├── routes/          # route definitions (health, auth, tasks)
├── handlers/        # request handlers
├── models/          # serde + sqlx models
├── auth/            # argon2 password hashing, session helpers
├── middlewares/     # require_auth, request metadata / metrics logging
├── error.rs         # AppError → HTTP response mapping
├── db.rs            # DB init + migrations
└── state.rs         # AppState, ApiMetrics
migrations/          # sqlx migrations (embedded into the binary at build time)
Dockerfile           # multi-stage production image
.dockerignore        # files excluded from the Docker build context
docker-compose.yml   # postgres + app services
requests.http        # API examples (JetBrains Http Client)
```

# 🦀 RUSTfulapi

A reusable, production-minded REST API template written in Rust. Built with [Axum](https://github.com/tokio-rs/axum) for HTTP, [SeaORM](https://github.com/SeaQL/sea-orm) for PostgreSQL access, Redis-backed sessions, JWT authentication, and OpenAPI documentation.

![License](https://img.shields.io/github/license/robatipoor/rustfulapi)

[![Lines Of Code](https://tokei.rs/b1/github/robatipoor/rustfulapi?category=lines)](https://github.com/robatipoor/rustfulapi)
[![Format check](https://github.com/robatipoor/rustfulapi/actions/workflows/code-style-checker.yml/badge.svg)](https://github.com/robatipoor/rustfulapi/actions/workflows/code-style-checker.yml)
[![Build Check](https://github.com/robatipoor/rustfulapi/actions/workflows/build-checker.yml/badge.svg)](https://github.com/robatipoor/rustfulapi/actions/workflows/build-checker.yml)
[![Test](https://github.com/robatipoor/rustfulapi/actions/workflows/test.yml/badge.svg)](https://github.com/robatipoor/rustfulapi/actions/workflows/test.yml)
[![Clippy Check](https://github.com/robatipoor/rustfulapi/actions/workflows/code-linter.yml/badge.svg)](https://github.com/robatipoor/rustfulapi/actions/workflows/code-linter.yml)
[![Docker Image](https://github.com/robatipoor/rustfulapi/actions/workflows/image-builder.yml/badge.svg)](https://github.com/robatipoor/rustfulapi/actions/workflows/image-builder.yml)
[![Test Coverage](https://github.com/robatipoor/rustfulapi/actions/workflows/test-coverage.yml/badge.svg)](https://github.com/robatipoor/rustfulapi/actions/workflows/test-coverage.yml)
[![Codecov](https://codecov.io/gh/robatipoor/rustfulapi/branch/main/graph/badge.svg?token=BIMUKRJPE7)](https://codecov.io/gh/robatipoor/rustfulapi)
[![Dependency status](https://deps.rs/repo/github/robatipoor/rustfulapi/status.svg)](https://deps.rs/repo/github/robatipoor/rustfulapi)

![RUSTfulapi logo](./static/images/logo.jpg)

## Features

- **REST API with Axum** — structured handlers, extractors, and routing
- **PostgreSQL via SeaORM** — entities, repositories, and versioned migrations
- **Authentication** — Argon2 password hashing, RS256 access/refresh JWTs, Redis-backed sessions, revocation on password change
- **Two-factor authentication** — email-delivered login codes with expiry
- **Account flows** — registration, email activation, login, logout, profile management, password reset
- **Background email worker** — queued messages rendered from Tera templates with retry handling
- **OpenAPI / Swagger UI** — generated from handlers and DTOs with Utoipa
- **Layered configuration** — TOML files with profile-specific environment variable overrides
- **Structured logging & error tracking** — `tracing` with Bunyan JSON output and optional Sentry integration
- **Admin API** — paginated, sortable user listing restricted to admins
- **Testing** — unit tests and end-to-end API tests using `test-context`, WireMock, MailHog, PostgreSQL, and Redis
- **Docker & CI** — development Compose stack, Dockerfile, and GitHub Actions workflows

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) **1.94+** (Cargo edition 2024)
- [Docker](https://docs.docker.com/engine/install/)
- [Docker Compose](https://docs.docker.com/compose/install/)

### Required Docker services for development/testing

- [PostgreSQL](https://hub.docker.com/_/postgres) — database
- [Redis](https://hub.docker.com/_/redis) — sessions and short-lived codes
- [MailHog](https://hub.docker.com/r/mailhog/mailhog) — local SMTP and email viewer
- [MockServer](https://hub.docker.com/r/mockserver/mockserver) — external HTTP mocks for tests
- [pgAdmin](https://hub.docker.com/r/dpage/pgadmin4) — database administration (optional, dev stack)

## Quick Start

### Local development

The provided `run` script starts the required Docker services, resets/migrates the development database, loads `.env`, and starts the API server:

```bash
./run
```

Then open:

- Swagger UI: <http://127.0.0.1:8080/swagger-ui/>
- OpenAPI JSON: <http://127.0.0.1:8080/api-docs/openapi.json>
- Health check: <http://127.0.0.1:8080/api/v1/server/health_check>
- MailHog UI: <http://127.0.0.1:8025>

```bash
curl http://127.0.0.1:8080/api/v1/server/health_check
```

> **Note:** `scripts/init_db.sh` uses `migration refresh`, which drops and recreates the database schema. Do not point it at a database containing data you want to keep.

### Docker development stack

```bash
cd docker/dev
./up.sh
```

The dev stack runs PostgreSQL, Redis, MailHog, pgAdmin, MockServer, and the application image. Stop it with:

```bash
cd docker/dev
./down.sh
```

## Configuration

Configuration is loaded from `settings/` using [config-rs](https://github.com/rust-lang/config). The active profile is selected with `APP_PROFILE`:

| Profile | File | Typical use |
| --- | --- | --- |
| `dev` | `settings/dev.toml` | Local development |
| `test` | `settings/test.toml` | Automated tests |
| `prod` | `settings/prod.toml` | Production |

Files are layered: `settings/base.toml` provides defaults, the selected profile file overrides them, and environment variables override both.

### Environment variables

Environment overrides use the profile-specific prefix `<PROFILE>_APP` with `__` as the key separator:

```bash
export APP_PROFILE=prod

export PROD_APP__SERVER__ADDR=0.0.0.0
export PROD_APP__SERVER__PORT=8080

export PROD_APP__DB__HOST=db
export PROD_APP__DB__PORT=5432
export PROD_APP__DB__USERNAME=username
export PROD_APP__DB__PASSWORD=secret
export PROD_APP__DB__DATABASE_NAME=database_name

export PROD_APP__REDIS__HOST=redis
export PROD_APP__REDIS__PORT=6379

export PROD_APP__EMAIL__HOST=mailhog
export PROD_APP__EMAIL__PORT=1025
export PROD_APP__EMAIL__USERNAME=email_user
export PROD_APP__EMAIL__PASSWORD=email_pass
```

For the `dev` profile the prefix is `DEV_APP__...`; for `test` it is `TEST_APP__...`. See `docker/dev/.env` for a complete development example.

Main configuration sections in `settings/base.toml`:

- `[server]` — bind address and port
- `[db]` — PostgreSQL connection and pool settings (`max_connections`)
- `[redis]` — Redis connection
- `[email]` — SMTP connection
- `[secret]` — paths to RSA keys used for access and refresh JWTs
- `[sentry]` — Sentry DSN for error reporting
- `[worker]` — background email worker delay in seconds
- `[http]` — outbound HTTP client timeout in seconds

> **Security:** Replace the default credentials, RSA keys, and Sentry DSN before running in production.

## API Overview

Base URL in local development: `http://127.0.0.1:8080`

Protected endpoints require a bearer token:

```http
Authorization: Bearer <access_token>
```

### Endpoints

| Method | Path | Auth | Description |
| --- | --- | --- | --- |
| `GET` | `/api/v1/server/health_check` | — | Service health check |
| `GET` | `/api/v1/server/state` | — | Connectivity status for database, Redis, and email |
| `POST` | `/api/v1/user/register` | — | Register a new user |
| `PUT` | `/api/v1/user/active` | — | Activate account with the emailed code |
| `POST` | `/api/v1/user/login` | — | Login; returns tokens or triggers a 2FA email code |
| `POST` | `/api/v1/user/login2fa` | — | Complete login with the 2FA code |
| `GET` | `/api/v1/user/logout` | User | Invalidate the current session |
| `GET` | `/api/v1/user/password` | — | Request a password-reset code by `email` query parameter |
| `PUT` | `/api/v1/user/password` | — | Reset password using the emailed code |
| `GET` | `/api/v1/user/profile` | User | Get the current user's profile |
| `PUT` | `/api/v1/user/profile` | User | Update username, password, or 2FA setting |
| `POST` | `/api/v1/token/refresh` | — | Exchange a valid refresh token for new tokens |
| `POST` | `/api/v1/token/info` | User/System | Inspect the claims of an access token |
| `GET` | `/api/v1/admin/user/list` | Admin | Paginated user list |

Interactive documentation for all request/response schemas is available at `/swagger-ui/`.

### Example flow

```bash
BASE=http://127.0.0.1:8080

# 1. Register
curl -sS -X POST "$BASE/api/v1/user/register" \
  -H "Content-Type: application/json" \
  -d '{"username":"alice","email":"alice@example.com","password":"password123"}'

# 2. Read the activation code from MailHog (http://127.0.0.1:8025)
#    and activate the account with the returned user id and emailed code:
curl -sS -X PUT "$BASE/api/v1/user/active" \
  -H "Content-Type: application/json" \
  -d '{"user_id":"<user_id>","code":"<activation_code>"}'

# 3. Login
curl -sS -X POST "$BASE/api/v1/user/login" \
  -H "Content-Type: application/json" \
  -d '{"email":"alice@example.com","password":"password123"}'

# 4. Use the returned access token
curl -sS "$BASE/api/v1/user/profile" \
  -H "Authorization: Bearer <access_token>"
```

Error responses use a consistent shape:

```json
{
  "kind": "INVALID_INPUT_ERROR",
  "error_message": "validation failed",
  "code": null,
  "details": [["email", "email is not valid"]]
}
```

## Project Structure

```text
.
├── src/
│   ├── bin/            # app and migration binaries
│   ├── client/         # database, Redis, email, HTTP clients
│   ├── configure/      # configuration loading and clients setup
│   ├── constant/       # global constants and template engine
│   ├── dto/            # request/response DTOs and validation
│   ├── entity/         # SeaORM entities
│   ├── error/          # application errors and HTTP error mapping
│   ├── handler/        # Axum handlers and OpenAPI definitions
│   ├── migration/      # SeaORM migrations
│   ├── repo/           # database queries
│   ├── router/         # route registration
│   ├── server/         # app state, bootstrap, background messenger worker
│   ├── service/        # business logic (auth, tokens, sessions, email)
│   └── util/           # JWT claims, hashing, retry/task helpers, etc.
├── tests/
│   └── api/            # end-to-end API tests and helpers
├── settings/           # base/dev/test/prod TOML configuration
├── static/
│   ├── key/            # RSA key pairs for JWTs
│   ├── template/       # Tera email templates
│   └── images/
├── scripts/            # database/service init and helper scripts
├── docker/
│   ├── dev/            # development Compose stack
│   └── prod/           # production Compose examples
└── docs/               # ERD files and images
```

## Database & Migrations

SeaORM migrations live in `src/migration/`. Run pending migrations without resetting data:

```bash
cargo run --bin migration -- up -u "$DATABASE_URL"
```

To reset the schema and rerun all migrations in development/testing:

```bash
cargo run --bin migration -- refresh -u "$DATABASE_URL"
```

The init scripts (`scripts/init_db.sh`) start a PostgreSQL container and run `refresh` automatically.

The entity-relationship diagram is available at [`docs/schema.png`](./docs/schema.png) with the PlantUML source in [`docs/schema.puml`](./docs/schema.puml).

## Testing

Start the required services automatically and run the full suite:

```bash
./test
```

If PostgreSQL, Redis, MailHog, and MockServer are already running on their default ports:

```bash
APP_PROFILE=test cargo test
# unit tests only
APP_PROFILE=test cargo test --lib
# integration API tests only
APP_PROFILE=test cargo test --test api
```

The test suite uses:

- PostgreSQL on `localhost:5432` (`username` / `password`, database `database_name`)
- Redis on `localhost:6379`
- MailHog SMTP on `localhost:1025`
- MockServer on `localhost:8026`

## Development Tooling

```bash
# Format and verify
cargo fmt --all
cargo fmt --all -- --check

# Lint
cargo clippy --all-targets

# Type-check all targets
cargo check --all-targets
```

Install the repository git hooks for local checks:

```bash
cp ./scripts/git-hooks/* ./.git/hooks/
```

## Docker Services (dev)

The development Compose stack exposes:

| Service | Port(s) |
| --- | --- |
| Application | `8080` |
| PostgreSQL | `5432` |
| Redis | `6379` |
| MailHog SMTP / UI | `1025` / `8025` |
| pgAdmin | `5020` |
| MockServer | `8026` |

## Contributing

Contributions are welcome! Please fork the repository and open a pull request. If you find a bug or have an idea for improvement, open an issue first.

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

Licensed under the [MIT License](./LICENSE.md).

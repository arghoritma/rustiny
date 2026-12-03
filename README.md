# Rustiny

Full-stack starter for small applications: Axum and SQLite on the server,
with a Svelte 5 single-page client. Authentication, sessions, CSRF,
rate-limiting, and database migrations remain in Rust.

## Stack

- Rust 1.85, Axum 0.8, Tokio
- SQLite via rusqlite + r2d2, migrations embedded with `rusqlite_migration`
- Svelte 5 + Vite + Tailwind CSS v4 client, bundled into `web/static/`
- Argon2id password hashing and database-backed HttpOnly sessions
- Email drivers for log, SMTP, Resend, and Cloudflare

## Layout

```text
src/
  handler/        HTTP handlers and JSON API endpoints
  db/             one typed raw-SQL query per function
  middleware/     CSRF, sessions, security, rate limits, logging
  spa.rs          Svelte shell with the per-request CSRF token
web/client/       Svelte source: pages, components, client API, styles
web/static/       built Svelte assets served by Axum
migrations/       ordered embedded SQLite migrations
tools/dev/        cross-platform development lifecycle manager
```

## Getting Started

Prerequisites: Rust 1.85+, Bun 1.4+, and optionally `just`.

```sh
bun install
bun run client:build
just dev
```

Without `just`:

```sh
cargo run -p rustiny-dev -- run
```

The application runs at `http://localhost:8081` by default. In development,
verification and reset links are written to the server log when the email
driver is `log`.

## Commands

| Command | Purpose |
| --- | --- |
| `bun run client:check` | Type-check Svelte source |
| `bun run client:build` | Build Svelte into `web/static/` |
| `just client` | Build client via just |
| `just dev` | Run foreground development server |
| `just dev-bg` | Run managed background development server |
| `just dev-status` | Inspect managed server status |
| `just dev-stop` | Stop managed server |
| `just test` | Run Rust tests and Clippy |
| `just build` | Build client, then release Rust binary |

Do not run an unmanaged `cargo run` alongside `just dev` or `just dev-bg`.

## API and Client

The Svelte application uses same-origin cookies and sends the CSRF token from
the document's `<meta name="csrf-token">` as the `x-csrf-token` header for
state-changing requests. Current read endpoints are:

- `GET /api/session`
- `GET /api/todos`
- `GET /api/notes`

Keep validation and authorization in Rust. Svelte owns presentation and local
UI state; handlers own session checks, CSRF, business rules, and database
access.

## Database Migrations

Migrations live in `migrations/V{n}__name.sql` and are registered in
`src/db.rs`. They are compiled into the binary. Never modify an already
shipped migration; add a new sequential migration instead.

## Security Contract

- Passwords use Argon2id.
- Sessions are database-backed and stored in an HttpOnly, SameSite cookie.
- CSRF is enforced in production for every unsafe request.
- Auth routes are rate-limited per client IP.
- Proxy headers are trusted only when `TRUST_PROXY=true`.
- Never access rusqlite directly from an async handler; use `db::blocking`.

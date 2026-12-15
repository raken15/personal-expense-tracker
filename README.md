# Personal Expense Tracker

**Know where your money goes.**

A private, multi-user app for recording income and expenses, organizing transactions, and understanding spending over time. Built with a Rust API and a React frontend.

## What it does

- Record, edit, browse, and remove income and expense transactions.
- Organize transactions with personal categories and optional descriptions.
- Review recent activity and date-filtered income, expenses, and net totals.
- Keep totals separate for each currency; amounts use decimal-safe handling.
- Sign in with Auth0. The API validates access tokens and scopes data to the signed-in user.

The core app flows are implemented. Running the app locally requires PostgreSQL and Auth0 configuration; this repository does not provide a hosted public demo.

## Product showcase

A quick tour from the welcome screen through the signed-in workspace. Screenshots follow the numbered product flow.

| 01 · Landing | 02 · Sign in |
| --- | --- |
| ![Personal Expense Tracker landing page](docs/images/showcase-01-landing.png) | ![Auth0 sign-in page for Personal Expense Tracker](docs/images/showcase-02-sign-in.png) |

| 03 · Overview | 04 · Transactions |
| --- | --- |
| ![Overview with currency-separated summaries and recent activity](docs/images/showcase-03-overview.png) | ![Transaction form and paginated transaction list](docs/images/showcase-04-transactions.png) |

| 05 · Categories |
| --- |
| ![Category management page](docs/images/showcase-05-categories.png) |

## Technology and engineering

| Area | Technologies |
| --- | --- |
| Languages and toolchain | Rust 2024 (toolchain 1.100.0), TypeScript 7, SQL, CSS; Node.js 24+ |
| Frontend | React 19, React DOM, Auth0 React SDK 2.31, Vite 8, `@vitejs/plugin-react`, Oxlint |
| API | Axum 0.8, Tokio, SQLx 0.9, Serde/JSON, `rust_decimal`, `chrono`, `uuid` |
| Identity and HTTP | Auth0 Authorization Code + PKCE; `jsonwebtoken`, `reqwest` with rustls, `tower-http` CORS |
| Supporting crates | `base64`, `dotenvy`, `unicode-normalization`, `tracing`, `tracing-subscriber` |
| Persistence and contracts | PostgreSQL, SQLx migrations, constrained `NUMERIC` amounts, OpenAPI 3.1 |
| Quality and testing | `rustfmt`, Clippy, Cargo unit/integration tests, TypeScript build checks, Oxlint; test crates `tower` and `aws-lc-rs` |

### Engineering highlights

- **Financial correctness:** Exact decimal values are preserved across the UI, API, and PostgreSQL. Currency precision is validated, and reports keep currencies separate.
- **Tenant isolation:** Authenticated identities map to internal account IDs; owner-scoped queries and database constraints protect user data.
- **Hardened API boundary:** Explicit CORS, a 64 KiB JSON body limit, process-local rate limits, consistent problem responses, request IDs, and privacy-safe logs.
- **Testable persistence:** SQL migrations and PostgreSQL integration tests cover schema constraints and protected product flows.

The [backend crate manifest](backend/Cargo.toml) and [frontend package manifest](frontend/package.json) list direct dependencies; the checked-in lockfiles record resolved versions.

## Run locally

You'll need Rust (using the repository's [`rust-toolchain.toml`](rust-toolchain.toml)), PostgreSQL, and Node.js 24 or newer.

1. Set up PostgreSQL and the backend environment by following [local PostgreSQL setup](docs/local-postgres.md). Keep `backend/.env` local and untracked.
2. Configure an Auth0 Single Page Application and the frontend environment by following [frontend and Auth0 setup](docs/frontend-setup.md).
3. From the repository root, apply the database migration and start the API:

   ```powershell
   cd backend
   cargo run --locked --bin migrate
   cargo run --locked --bin personal-expense-tracker-api
   ```

   The migration command finishes before the API starts. Leave the API running in this terminal. Its liveness endpoint is [http://127.0.0.1:3000/health/live](http://127.0.0.1:3000/health/live).

4. In a second terminal, start the frontend:

   ```powershell
   cd frontend
   npm ci
   npm run dev
   ```

   Open the Vite URL shown in the terminal. Keep its origin consistent in the Auth0 application settings and the API's `API_ALLOWED_ORIGINS`.

## Project documentation

- [Architecture](ARCHITECTURE.md)
- [Authentication](docs/authentication.md)
- [API contract](docs/api-contract.md) and [OpenAPI schema](docs/openapi.yaml)
- [Data model](docs/data-model.md)
- [Testing, security, and operations](docs/testing-security-operations.md)
- [Dependency policy](docs/dependency-policy.md)
- [Decision records](docs/decisions/)

## Checks

Frontend checks run from `frontend`:

```powershell
npm run lint
npm run build
```

Backend tests run from `backend` with `cargo test --locked`. PostgreSQL integration tests require a separate disposable test database; see [local PostgreSQL setup](docs/local-postgres.md#integration-database). Do not point cleanup-capable tests at your persistent local database.

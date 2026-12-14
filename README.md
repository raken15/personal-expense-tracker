# Personal Expense Tracker

Public, multi-user application for tracking income and expenses with Rust and React. The API connects to PostgreSQL, checks database readiness, validates Auth0 access tokens, maps identities to internal accounts, and applies shared HTTP error, CORS, body-size, rate-limit, and request-logging policies. The frontend includes Auth0 sign-in, a currency-separated overview, and category and transaction management screens.

## MVP
- Auth0 sign-in and API access tokens; the API validates identity and owns authorization.
- User-owned categories and transactions with tenant-safe persistence.
- Multiple ISO 4217 currencies, kept separate in reports; no conversion.
- Decimal-safe amounts across database, API, and frontend.

## Technology
The planned MVP stack is Rust, Axum, Tokio, SQLx, PostgreSQL, React, TypeScript, Vite, and Auth0. The initialized API currently uses Axum and Tokio; the frontend uses React, TypeScript, and Vite. ADR 006 records the current authentication choice. ADR 002 is historical and superseded. Rust and npm dependency lockfiles are checked in.

## Run locally
Follow [local PostgreSQL setup](docs/local-postgres.md), copy `backend/.env.example` to `backend/.env`, and configure the runtime and Auth0 API values. Follow [frontend and Auth0 setup](docs/frontend-setup.md) to set up the Auth0 SPA and copy `frontend/.env.example` to `frontend/.env.local`. Start the API from `backend` with `cargo run --locked --bin personal-expense-tracker-api` (http://127.0.0.1:3000/health/live), then start Vite with `cd frontend; npm ci; npm run dev`. Keep the frontend origin in `API_ALLOWED_ORIGINS`; the defaults permit the usual localhost Vite origins. The frontend requires Node.js 24 or newer.

## Documentation
Start with [architecture](ARCHITECTURE.md). Detailed contracts: [authentication](docs/authentication.md), [API](docs/api-contract.md), [OpenAPI 3.1 schema](docs/openapi.yaml), [data model](docs/data-model.md), [testing/security/operations](docs/testing-security-operations.md), and [dependency policy](docs/dependency-policy.md). Decision records are in [docs/decisions](docs/decisions/).

## Database setup
See [local PostgreSQL setup](docs/local-postgres.md) for native Windows service, separate role, connection URL, migration, readiness, and persistence verification instructions. The API uses `DATABASE_URL`; `cargo run --bin migrate` uses `MIGRATION_DATABASE_URL`. Keep these roles separate and keep `backend/.env` untracked.

To run PostgreSQL integration checks, use a separate disposable database and set its URL as directed in the test instructions. Do not use the persistent product database for cleanup-capable checks.

## Status
Milestones 1 through 5 are implemented in code. The frontend builds and lints, and includes Auth0 integration plus category, transaction, and summary screens. Live browser acceptance with the owner's Auth0 tenant and persistent database remains to be completed in Milestone 6. The API hardening foundation includes modular account/auth/API boundaries, consistent problem responses and request IDs, configured CORS, a 64 KiB JSON body limit, process-local IP/account rate limits, and privacy-safe JSON request logs. Docker and WSL are not required.

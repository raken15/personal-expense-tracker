# Personal Expense Tracker

Public, multi-user application for tracking income and expenses with Rust and React. The repository currently contains a runnable project skeleton; product functionality is not implemented yet.

## MVP
- Auth0 sign-in and API access tokens; the API validates identity and owns authorization.
- User-owned categories and transactions with tenant-safe persistence.
- Multiple ISO 4217 currencies, kept separate in reports; no conversion.
- Decimal-safe amounts across database, API, and frontend.

## Technology
The planned MVP stack is Rust, Axum, Tokio, SQLx, PostgreSQL, React, TypeScript, Vite, and Auth0. The initialized API currently uses Axum and Tokio; the frontend uses React, TypeScript, and Vite. ADR 006 records the current authentication choice. ADR 002 is historical and superseded. Rust and npm dependency lockfiles are checked in.

## Run locally
Start the API with `cd backend; cargo run --locked` (http://127.0.0.1:3000/health/live). Start the frontend in another terminal with `cd frontend; npm ci; npm run dev` (Vite prints its local URL). The frontend requires Node.js 24 or newer.

## Documentation
Start with [architecture](ARCHITECTURE.md). Detailed contracts: [authentication](docs/authentication.md), [API](docs/api-contract.md), [OpenAPI 3.1 schema](docs/openapi.yaml), [data model](docs/data-model.md), [testing/security/operations](docs/testing-security-operations.md), and [dependency policy](docs/dependency-policy.md). Decision records are in [docs/decisions](docs/decisions/).

## Database setup
Set `DATABASE_URL` to a PostgreSQL database, then run `cd backend; cargo run --bin migrate` to apply the versioned SQLx migrations. To run the PostgreSQL integration check, set `DATABASE_URL` to a disposable database and run `cd backend; cargo test`.

## Status
Milestones 1 and 2 are complete. The Rust API serves a liveness response; decimal-safe money and currency rules, the versioned ISO 4217 snapshot, PostgreSQL migrations, and domain/schema checks are implemented. Auth0, product routes, and frontend features are not implemented yet. The GitHub remote is connected; CI is deferred. Docker and WSL are not required by default.

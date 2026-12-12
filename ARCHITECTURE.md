# Personal Expense Tracker Architecture

## Status
Milestone 1 is complete. The Rust API and React/TypeScript/Vite projects have locked dependencies; the API currently serves only a liveness route, and the frontend is a placeholder. No money rules, database, authentication, or product features are implemented. Milestone 2 (money rules and PostgreSQL schema) is next.

## Product
A public multi-user application for recording income and expenses, with user-owned transactions and categories. The MVP supports multiple currencies but keeps totals separate and does not convert.

## System
A modular monolith: one Rust/Axum/Tokio API using SQLx and PostgreSQL, with a separate React/TypeScript/Vite frontend and Auth0 identity provider. Production requires HTTPS, secure configuration, privacy-safe logs, monitoring, and restorable backups. Hosting and CI vendor remain future choices.

## Boundaries and decisions
Backend capabilities initially cover identity, categories, transactions, and reporting. Keep HTTP, application use cases, domain rules, and persistence distinct where useful. Auth0/JWKS validation stays behind an authentication boundary; domain code uses internal UUIDs.

- Authentication: Auth0 Authorization Code + PKCE; in-memory browser token handling and bearer API access tokens. API validates issuer, audience, signature, expiry and required subject. Email verification is not required for MVP; email is optional profile data. See ADR 006 and docs/authentication.md.
- Ownership: internal user IDs, owner-scoped queries, and composite foreign keys; PostgreSQL RLS is out of MVP. See ADR 005 and docs/data-model.md.
- Money: PostgreSQL NUMERIC(15,3), Rust decimal, JSON decimal strings, and currency-specific scale validation. See ADR 003.
- Currency: supported, versioned ISO 4217 allow-list; reports remain separated by currency and conversion is out of scope. See ADR 004.

API and machine-readable OpenAPI contracts are in docs/api-contract.md and docs/openapi.yaml. Persistence rules are in docs/data-model.md; testing, security, and operations acceptance is in docs/testing-security-operations.md.

## Planned layout
backend/ Rust API; frontend/ React app; tests/ cross-cutting tests; docs/ contracts and ADRs; .github/workflows/ CI definitions. Docker, WSL, and provider-specific hosting are not assumed.

## Implementation sequence
Milestone 1 initialized the backend/frontend projects and locked dependencies. Continue with money/currency domain rules and database migrations, then Auth0 validation and identity provisioning, tenant-safe categories and transactions, API and grouped reports, frontend integration, and acceptance hardening. The detailed sequence and completion checks are in IMPLEMENTATION_PLAN.md. Apply the acceptance gates in docs/testing-security-operations.md. Account deletion/retention policy must be settled before public launch, but does not block local implementation.

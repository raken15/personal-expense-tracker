# Personal Expense Tracker Architecture

## Status
Milestones 1 through 5 are implemented in code, and Milestone 6 acceptance close-out is documented. Backend acceptance checks pass, including PostgreSQL-backed category, transaction, pagination, and summary route checks. The transaction list response includes the authenticated user's active-transaction count; the frontend displays the current row range and places Older before Newer. The API has a bounded PostgreSQL pool, database readiness, Auth0 RS256/JWKS validation, atomic internal account provisioning at `/api/v1/me`, consistent problem responses, request IDs, explicit CORS, body limits, process-local rate limits, and structured privacy-safe request logs. Decimal-safe money and currency rules and PostgreSQL migrations for users, external identities, categories, and transactions are implemented. The frontend uses Auth0 with memory-only tokens and provides category, transaction, and per-currency summary screens. Live checks verified sign-in/out, category and transaction flows, currency-separated summaries, and invalid amount/currency handling. The owner reported successful pagination across 2 pages with 25 transactions at the normal page size of 20 and correct recovery after deleting both the top and bottom rows on page 2. Browser controls prevented invalid date/time components from being entered; this confirms client-side validation, not API validation. An earlier check with 8 transactions across 3 pages at a temporary page size of 3 was also owner-accepted. See [live acceptance results](docs/acceptance-results.md).

## Product
A public multi-user application for recording income and expenses, with user-owned transactions and categories. The MVP supports multiple currencies but keeps totals separate and does not convert.

## System
A modular monolith: one Rust/Axum/Tokio API using SQLx and PostgreSQL, with a separate React/TypeScript/Vite frontend and Auth0 identity provider. Production requires HTTPS, secure configuration, privacy-safe logs, monitoring, and restorable backups. Hosting and CI vendor remain future choices.

## Boundaries and decisions
Backend capabilities initially cover identity, categories, transactions, and reporting. Keep HTTP, application use cases, domain rules, and persistence distinct where useful. Auth0/JWKS validation stays behind an authentication boundary; account provisioning is an application service; domain code uses internal UUIDs. Local configuration separates the runtime database URL from the migration URL; see docs/local-postgres.md.

- Authentication: Auth0 Authorization Code + PKCE; in-memory browser token handling and bearer API access tokens. API validates issuer, audience, signature, expiry and required subject. Email verification is not required for MVP; email is optional profile data. See ADR 006 and docs/authentication.md.
- Ownership: internal user IDs, owner-scoped queries, and composite foreign keys; PostgreSQL RLS is out of MVP. See ADR 005 and docs/data-model.md.
- Money: bounded PostgreSQL NUMERIC with range, scale, and currency-precision checks; Rust decimal; JSON decimal strings. The unconstrained SQL type prevents PostgreSQL from silently rounding before checks. See ADR 003.
- Currency: supported, versioned ISO 4217 allow-list from the SIX 2026-09-17 snapshot; reports remain separated by currency and conversion is out of scope. See ADR 004.
- Category snapshots: transactions retain the category name captured at transaction creation or update. Later category renames and soft deletes do not rewrite historical transaction names.

API and machine-readable OpenAPI contracts are in docs/api-contract.md and docs/openapi.yaml. Persistence rules are in docs/data-model.md; testing, security, and operations acceptance is in docs/testing-security-operations.md.

## Planned layout
backend/ Rust API; frontend/ React app; tests/ cross-cutting tests; docs/ contracts and ADRs; .github/workflows/ CI definitions. Docker, WSL, and provider-specific hosting are not assumed.

## Implementation sequence
Milestones 1 through 5 established the projects, money and currency rules, PostgreSQL migrations, Auth0 validation, identity provisioning, shared API boundary controls, and frontend product flows. Milestone 6 completes full-stack acceptance and operational documentation. The detailed sequence and completion checks are in IMPLEMENTATION_PLAN.md. Apply the acceptance gates in docs/testing-security-operations.md. Account deletion and retention policy must be settled before public launch, but do not block local implementation.

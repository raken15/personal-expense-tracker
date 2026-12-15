# Architecture

## Overview

Personal Expense Tracker is a private, multi-user application for recording income and expenses. A React frontend authenticates with Auth0 and sends access tokens to a Rust API. The API validates each token, resolves the caller to an internal account, and accesses PostgreSQL using owner-scoped queries.

```mermaid
flowchart LR
    Browser["React + TypeScript frontend"] -->|"Sign in / access token"| Auth0["Auth0"]
    Browser -->|"Bearer API requests"| API["Rust API"]
    API -->|"Fetch JWKS signing keys"| Auth0
    API -->|"SQLx queries"| DB[("PostgreSQL")]
```

## Current state

The API and frontend implement the core product flows: Auth0 sign-in, category and transaction management, cursor-based transaction browsing, and date-filtered summaries. Live acceptance with the configured Auth0 application and PostgreSQL database is documented in [acceptance results](docs/acceptance-results.md).

The application is intended to run locally. Public production operation still requires deployment-specific configuration, monitoring, tested backup and restore procedures, and a defined data export, deletion, and retention policy.

## Product and data rules

- Each user's categories and transactions are private to that account.
- Income and expenses are recorded as decimal-safe amounts.
- Summaries group totals by currency; the application does not convert currencies.
- A transaction keeps the category name captured when it is created or updated. Later category changes do not rewrite that historical name.
- Dates in summary filters use inclusive UTC date ranges.

## Components and stack

| Component | Implementation | Responsibility |
| --- | --- | --- |
| Frontend | TypeScript, React, Vite, CSS, Auth0 React SDK | Sign-in experience, overview, category and transaction screens |
| Identity | Auth0, Authorization Code + PKCE | User sign-in and API access-token issuance |
| API | Rust 2024, Axum, Tokio, Serde, `jsonwebtoken`, `reqwest` with rustls | Token validation, account mapping, input validation, product routes, and shared HTTP policies |
| Persistence | PostgreSQL, SQLx, SQL migrations, `rust_decimal` | Persistent accounts, external identities, categories, transactions, and exact monetary values |
| Diagnostics | `tracing`, `tracing-subscriber` | Structured JSON request logs |

The backend is a modular monolith built with Axum, Tokio, and SQLx. Authentication, account provisioning, domain rules, HTTP handling, and persistence are kept in distinct boundaries where useful.

## Security and persistence

- Auth0 uses Authorization Code + PKCE; the frontend keeps access tokens in memory.
- The API validates token signature, issuer, audience, expiry, and subject using Auth0 signing keys.
- Application records are scoped to the authenticated internal user ID. Composite database constraints reinforce ownership relationships.
- Runtime and migration database credentials are separate; local secrets stay in ignored environment files.
- CORS is explicitly configured. Request limits, process-local rate limits, request IDs, and privacy-safe structured logs apply at the API boundary.

## Key decisions

- [Authentication](docs/decisions/006-auth0-api-authentication.md): Auth0 tokens are validated by the API; internal account IDs drive authorization.
- [Data isolation](docs/decisions/005-user-data-isolation.md): owner-scoped access and database constraints protect user data.
- [Decimal money](docs/decisions/003-decimal-money-representation.md): exact decimal values are used across persistence and API boundaries.
- [Multiple currencies](docs/decisions/004-multi-currency-support.md): currencies are supported independently and are not converted.
- [Modular monolith](docs/decisions/001-modular-monolith.md): one API service with distinct internal boundaries.

## Further documentation

- [API contract](docs/api-contract.md) and [OpenAPI schema](docs/openapi.yaml)
- [Authentication](docs/authentication.md)
- [Data model](docs/data-model.md)
- [Testing, security, and operations](docs/testing-security-operations.md)
- [Local PostgreSQL setup](docs/local-postgres.md)
- [Implementation plan](IMPLEMENTATION_PLAN.md)

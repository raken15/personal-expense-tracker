# Architecture documentation review

**Status:** Updated 2026-12-12 to reflect the current implementation contracts.

## Overall assessment

The architecture and supporting contracts are sufficient to begin the local MVP implementation. The approved direction remains a Rust/Axum/Tokio/SQLx/PostgreSQL modular monolith with a React/TypeScript/Vite frontend and Auth0 API authentication. ADR 006 is current; ADR 002 is historical and superseded.

The detailed documents now specify the principal implementation rules that were previously open: token transport and validation, identity mapping, user ownership constraints, decimal bounds and encoding, supported currency policy, API routes and errors, migrations, and security-focused acceptance tests. This review supersedes the earlier statements below that described those topics as wholly undecided. No architecture redesign is indicated.

## Files reviewed

- [README.md](README.md)
- [ARCHITECTURE.md](ARCHITECTURE.md)
- [ADR 001: Modular Monolith](docs/decisions/001-modular-monolith.md)
- [ADR 002: Session Authentication (superseded)](docs/decisions/002-session-based-authentication.md)
- [ADR 003: Decimal-Safe Monetary Values](docs/decisions/003-decimal-money-representation.md)
- [ADR 004: Multi-Currency Without MVP Conversion](docs/decisions/004-multi-currency-support.md)
- [ADR 005: User Data Isolation](docs/decisions/005-user-data-isolation.md)
- [ADR 006: Auth0 API Authentication](docs/decisions/006-auth0-api-authentication.md)
- [Authentication implementation notes](docs/authentication.md)
- [API contract](docs/api-contract.md)
- [Data model and persistence contract](docs/data-model.md)
- [Testing, security, and operations acceptance](docs/testing-security-operations.md)
- [Dependency and repository policy](docs/dependency-policy.md)
- [OpenAPI schema](docs/openapi.yaml)

## Resolved for implementation

- **Authentication:** Auth0 Authorization Code + PKCE in the browser, in-memory token cache, bearer access tokens, required JWT checks, bounded JWKS refresh behavior, exact issuer-subject identity mapping, and disabled-account checks are specified. Email verification is not required; email is optional and never an identity key.
- **Tenant isolation:** internal user UUIDs, owner-scoped reads and writes, composite ownership foreign keys, soft deletion, and no PostgreSQL RLS in the MVP are specified.
- **Money and currency:** PostgreSQL `NUMERIC(15,3)`, decimal strings in JSON, bounds, currency-specific scale validation, a versioned ISO 4217 allow-list, and currency-separated totals are specified. Conversion and mixed-currency arithmetic are out of scope.
- **API and browser boundary:** routes, pagination, UTC reporting windows, error shape/statuses, body limit, explicit-origin CORS, and bearer-token transport are specified across the API contract and OpenAPI document.
- **Persistence and verification:** identity/category uniqueness, soft deletes, timestamps, atomic operations, forward-only migrations, and domain/database/API/security test expectations are documented.
- **Operations baseline:** typed configuration, secret handling, privacy-safe logs, readiness/liveness, rate limits, bounded database/JWKS operations, backups, and public-launch expectations are documented.

## Remaining decisions and limits

These items do not block a local MVP implementation, but must be handled at the appropriate point:

1. **Public-launch account policy:** the product owner must define data export, deletion requests, and financial-record retention before public launch. Auth0 identity deletion does not delete application records.
2. **Environment-specific Auth0 and database settings:** tenant/issuer, API audience, callback/logout/web origins, database URL, and production secrets are deployment configuration. Use local examples/placeholders only; do not commit secret values.
3. **Dependency versions:** exact maintained crate and npm package versions are intentionally selected when initializing projects, then recorded in lockfiles. Review current upstream support and compatibility at that time.
4. **Hosting and CI vendor:** remain open by design. Keep local implementation provider-neutral; choose hosting/CI when deployment is in scope.
5. **Currency allow-list maintenance:** the accepted contract requires a checked-in, versioned list, but its initial data source/version and update procedure should be recorded when the list is added.

## Implementation sequence

Proceed with project initialization, then domain rules and tenant-safe schema, Auth0 validation/provisioning, protected API and reports, frontend integration, and acceptance hardening. Keep provider authentication behind an adapter and validate database ownership constraints with PostgreSQL-backed tests. This order follows the approved contracts and avoids revisiting settled ADR decisions.

## Review outcome

No blocking architecture decision remains for local MVP work. The proposed "implementation-ready domain, security, and API design" phase is complete through the current documents; it should not be treated as work that must precede project initialization. Reassess this review if implementation reveals a concrete contradiction or missing behavior, and update the authoritative contract before relying on a changed decision.

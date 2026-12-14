# Testing, Security, and Operations Acceptance

These are implementation/release gates. Implemented checks cover money and currency domain rules, PostgreSQL schema constraints, JWT validation, JWKS refresh/outage behavior, concurrent identity provisioning, account policy, and PostgreSQL-backed category/transaction/report routes. API-boundary checks cover problem responses, request IDs, readiness errors, explicit CORS, body limits, and per-IP/per-account rate limiting. Frontend product flows are implemented and build/lint pass; live browser acceptance remains pending configured Auth0 and persistent PostgreSQL. Production deployment, monitoring, backup/restore, and CI security automation remain future work.

## Tests
- Domain unit: amount bounds/scale, ISO currencies, income/expense semantics, normalization, UTC date limits, summaries split by currency.
- PostgreSQL integration: migrations from empty DB, unique identity/category constraints, composite tenant FK, soft deletion, precision checks, atomic writes.
- Protected API integration: category normalization, duplicate names, owner-scoped reads and mutations, transaction validation and snapshots, cursor pagination, soft deletion, inclusive summary bounds, and per-currency isolation.
- Account provisioning integration: public account service behavior against the disposable PostgreSQL database; shared connection setup is in `backend/tests/support`.
- API/auth boundary: missing/invalid/expired/wrong issuer/audience token, claims, disabled account, provisioning, authentication errors, malformed/oversized bodies, and rate limiting. Authenticated endpoint handlers are also exercised against PostgreSQL with owner-scoped fixture accounts.
- Isolation: user A cannot list/read/update/delete/link/summarize/infer user B records via guessed IDs; verify API and database constraints.
- Frontend: Auth0 sign-in, category and transaction CRUD, pagination, summary date filters and currency separation, loading/error states, and decimal strings end-to-end. Live checks require the configured Auth0 application and persistent database.
- Auth adapter: JWKS cache, unknown kid refresh, rotation, outage; fail closed with bounded timeout/cache.
- API boundary: response schemas/media types, request ID propagation, allowed/disallowed CORS and preflight, exact body-size boundary, rate-limit scopes and `Retry-After`.

Tests under `backend/tests` are separate integration-test crates and use the library's public interface. Unit tests that inspect private state or test-only routes stay with their source modules; focused money, configuration, and rate-limit cases remain beside their implementation.

## Security
TLS at public edge. Secrets only managed secret store or ignored local env. Fixed JWT algorithm allow-list; verify signature, issuer, audience, exp, nbf, subject. HTTPS JWKS with bounded cache/timeouts; fail closed. Explicit configured CORS origins, no wildcard. Auth0 SDK memory storage; no localStorage/sessionStorage, query tokens, or cookie auth. In-process rate limit per direct peer IP/account, return 429 with `Retry-After`; forwarded IP headers are untrusted. Validate all input, parameterized SQL. Generic problem responses and request IDs. Structured JSON logs exclude tokens, auth headers, unnecessary email, descriptions, amounts, and request bodies. CI before public launch needs dependency audit and secret scan; no critical/high known vulnerability without a documented owner-approved exception.

## Operations
Typed startup configuration: DB URL, optional paired Auth0 issuer/audience for local development, allowed origins, bind address, log level, and configurable rate limits. Structured JSON request logs include timestamp, level, request ID, route template, status, and duration. Liveness has no dependency check; readiness checks PostgreSQL. Production-mode startup enforcement, alerting, encrypted automated backups, restore rehearsal, incident contact, and CI security checks remain deployment/release work. Hosting and CI vendor remain open; local implementation stays provider-neutral.

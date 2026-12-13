# Testing, Security, and Operations Acceptance

These are implementation/release gates. Milestone 2 currently implements domain unit checks for amount bounds, currency precision, and allow-list membership, plus a PostgreSQL integration check for migration application, identity uniqueness, tenant-safe category references, money constraints, category soft deletion, and rollback. Authentication, API, frontend, and operational checks remain future work.

## Tests
- Domain unit: amount bounds/scale, ISO currencies, income/expense semantics, normalization, UTC date limits, summaries split by currency.
- PostgreSQL integration: migrations from empty DB, unique identity/category constraints, composite tenant FK, soft deletion, precision checks, atomic writes.
- API: missing/invalid/expired/wrong issuer/audience token, claims, disabled account, provisioning, each route and error schema, malformed/oversized bodies, pagination, rate limiting.
- Isolation: user A cannot list/read/update/delete/link/summarize/infer user B records via guessed IDs; verify API and database constraints.
- Frontend contract: OpenAPI behavior, decimal strings end-to-end.
- Auth adapter: JWKS cache, unknown kid refresh, rotation, outage; fail closed with bounded timeout/cache.

## Security
TLS at public edge. Secrets only managed secret store or ignored local env. Fixed JWT algorithm allow-list; verify signature, issuer, audience, exp, nbf, subject. HTTPS JWKS with bounded cache/timeouts; fail closed. Explicit CORS origins, no wildcard. Auth0 SDK memory storage; no localStorage/sessionStorage, query tokens, or cookie auth. Rate limit per IP/account, return 429 Retry-After. Validate all input, parameterized SQL. Generic errors/request IDs. Logs exclude tokens, auth headers, unnecessary email, descriptions, amounts, request bodies. CI before public launch has dependency audit and secret scan; no critical/high known vulnerability without documented owner-approved exception.

## Operations
Typed startup configuration: DB URL, Auth0 issuer/audience, allowed origins, bind address, log level, limits. Separate environments; missing production values fail startup. Structured JSON logs: timestamp, level, service, env, request ID, route template, status, duration. Liveness no dependency check; readiness checks PostgreSQL. Alert on sustained 5xx, auth/JWKS failure, DB saturation, backup failure. Bound pool and query timeouts. Encrypted automated PostgreSQL backups with retention; rehearse isolated restore before launch and periodically. Public launch requires TLS, secrets, tested restore, monitoring, incident contact. Hosting and CI vendor remain open; local implementation stays provider-neutral.

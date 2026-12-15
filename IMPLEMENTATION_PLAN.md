# Personal Expense Tracker MVP Implementation Plan

This plan is the agreed sequence for implementing the local MVP. Work one milestone at a time, using small explained steps. At milestone boundaries, summarize what works and pause when that helps the project owner review or ask questions.

## Source of truth and decision-making

- Follow the current repository instructions, architecture, accepted ADRs, and API, data model, authentication, testing/security/operations, dependency, and OpenAPI documents throughout implementation.
- ADR 002 is superseded by ADR 006. Follow ADR 006 for authentication.
- If implementation reveals a conflict or missing requirement, explain it and update the relevant documentation before changing direction.
- When choosing an option the documentation does not specify, explain the choice and why, including important tradeoffs. Ask the owner before proceeding with a consequential product or architecture choice. For routine, reversible implementation details, make a reasonable choice and explain it.
- Report only checks that were actually run and their observed results.

## Current progress

- **Milestone 1: complete.** Rust API and React/TypeScript/Vite skeletons are initialized with lockfiles. The API liveness route and frontend were started successfully; both projects built.
- **Milestone 2: complete.** Added decimal-safe money and currency rules, a versioned ISO 4217 allow-list, PostgreSQL migrations, and domain/schema checks. Five domain tests and one PostgreSQL schema integration test passed. The schema uses unconstrained `NUMERIC` with explicit bounds and scale checks because a NUMERIC typmod rounds values before constraints can reject excess scale.
- **Milestone 3: complete.** Added a bounded PostgreSQL runtime pool, separate migration URL and role grants, readiness endpoint, Auth0 RS256/JWKS token validation with bounded JWKS caching, and atomic internal identity provisioning at `/api/v1/me`. The owner created local PostgreSQL roles, confirmed persistent data after service restart, configured the Auth0 API, and received a successful live `/api/v1/me` response. Automated JWT validation, JWKS refresh/outage, identity mapping, concurrency, and PostgreSQL schema checks passed against the disposable test database.
- **Milestone 3d: complete.** Separated account provisioning from Auth0 token verification and HTTP routing; added shared problem responses, request IDs, explicit CORS, a 64 KiB JSON request limit, configurable process-local IP/account rate limits, and privacy-safe JSON request logs. Corrected ADR and project status text, API/OpenAPI contract paths and errors, and separated PostgreSQL account/schema integration tests from unit tests that need private module access. Verification: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (17 unit tests and two PostgreSQL integration tests), frontend build/lint, and Redocly OpenAPI lint passed. Redocly reports only the optional missing license metadata recommendation.
- **Milestone 4:** complete. Categories, transactions, and currency-separated summaries are implemented and backend route acceptance checks pass.
- **Milestone 5:** frontend implementation complete; frontend build and lint pass. Live browser acceptance with configured Auth0 and the persistent PostgreSQL database remains for Milestone 6.
- **Milestone 6:** complete (acceptance results documented). Live acceptance on 2026-12-15 verified sign-in/out, category and transaction flows, currency-separated summaries, and invalid amount/currency handling. A summary error-visibility gap found during the reversed-date-range check was fixed and rechecked. The transaction API now returns an owner-scoped active total, and the UI shows the row range with Older on the left and Newer on the right. The owner reported successful pagination across 2 pages with 25 transactions at the normal page size of 20, and correct recovery after deleting both the top and bottom rows on page 2. Browser controls prevented invalid date/time components from being entered; this confirms client-side validation, not API validation. An earlier check with 8 transactions across 3 pages at a temporary page size of 3 was also owner-accepted. The owner confirmed cleanup of the previously noted temporary pagination transactions completed successfully; no account data was accessed or changed for this documentation update. See [live acceptance results](docs/acceptance-results.md).
- **Next:** Begin Milestone 7 preparation, keeping it provider-neutral and preparation-only.
- Start each milestone on a descriptively named branch and do its work there. If several branches are needed, work on them one at a time. Avoid pushing directly to `main` when the repository workflow allows.

## Milestone 1 — Create the runnable project skeleton

### Steps

1. Check installed Rust and Node tools; choose compatible, maintained dependencies.
2. Create the Rust API and React/TypeScript/Vite projects.
3. Add basic entry points and lock dependency versions.

**Outcome:** Both projects build and start, with no product features yet.

**Why first:** Later work needs a working place to live, and this confirms the toolchain before adding complexity.

**Likely changes:** `backend/`, `frontend/`, `.gitignore`, Rust toolchain and package metadata.

**Learn:** Project manifests describe how to build an app and which libraries it uses. Lockfiles record the exact dependency versions selected.

**Verify / done:** Build and start both projects. No database, sign-in, or product screens are part of this milestone.

**Dependencies / risks:** Rust and Node must be available. GitHub setup and CI can wait; they are not needed for a local MVP.

## Milestone 2 — Implement money rules and the database schema

**Outcome: complete.** Money parsing uses Rust decimal values and JSON text input rules; currency support is versioned from SIX ISO 4217 List One published 2026-09-17. SQLx migrations define users, external identities, categories, and transactions with ownership, uniqueness, soft deletion, currency precision, and amount bounds. A migration runner is available as `cargo run --bin migrate` with `DATABASE_URL` set.

### 2a. Add amount and currency rules

Implement decimal-safe amounts, supported currency codes, currency-specific precision, and documented bounds.

**Learn:** Decimal types avoid the small representation errors that binary floating-point can introduce. Currency precision determines how many fractional digits an amount may have.

**Verify / done:** Five domain unit tests cover valid and invalid amounts, lower/upper bounds, currency precision, and unsupported currencies.

### 2b. Add the PostgreSQL schema

Create migrations for users, external identities, categories, and transactions, including ownership constraints, uniqueness, and soft deletion.

**Learn:** A database constraint is a rule PostgreSQL enforces even if application code makes a mistake. Composite foreign keys can prevent one user's transaction from referring to another user's category.

**Verify / done:** Migrations ran against an empty PostgreSQL database. The integration check covers unique identity constraints, cross-user category references, amount scale and currency checks, soft-deleted category name reuse, and rollback of writes.

**Why this milestone comes before API features:** Authentication and routes depend on a sound financial model and tenant-safe storage.

**Likely changes:** Backend domain and database modules, a versioned currency list, and SQLx migrations.

**Dependencies / risks:** PostgreSQL is needed for database verification. A disposable database is sufficient for migration tests; local product use needs a persistent database, set up in Milestone 3. Record the currency list's source and version when adding it.

## Milestone 3 — Set up persistent local PostgreSQL and add Auth0

### 3a. Connect the backend to a persistent local database

Install or use a native local PostgreSQL server, start and enable its service, and create the application database and database roles. Keep its data across API and service restarts; do not use a one-off test database for normal local use. Configure separate runtime and migration connection settings through the local environment, keep credentials out of source control, and document the required setup. No Docker or WSL dependency is assumed.

Connect the backend through a bounded SQLx pool, apply migrations with the migration runner using the migration role, and add database readiness reporting. Document both connection settings and roles; keep runtime privileges limited to its required queries and writes.

**Learn:** The PostgreSQL server stores data independently of the API process. Restarting the API should not recreate or erase the database.

**Verify / done:** Start the PostgreSQL service, create the database and roles, apply migrations, write a verification row, restart the API and database service, and confirm the row remains available. Readiness reports PostgreSQL unavailable when it cannot connect. Keep a separate disposable database for integration tests.

### 3b. Validate API access tokens

Implement the authentication boundary, including token signature and claim validation, bounded JWKS caching, refresh, and failure behavior.

**Learn:** A JWT is a signed statement from the identity provider. The API checks that it is authentic and intended for this API before trusting its identity.

**Verify / done:** Checks cover invalid signature, issuer, audience, expiry, `nbf`, subject, signing algorithm, and key refresh or outage cases.

### 3c. Map identities to application users

Map the verified issuer and subject to an internal user UUID. Provision first-time users atomically and reject disabled accounts.

Add the protected `GET /api/v1/me` endpoint to return the caller's internal account.

**Learn:** Auth0 identifies the person externally; the app's internal UUID is used for its own authorization and data ownership.

**Verify / done:** Checks cover first-time and existing identity lookup, concurrent first-time provisioning, optional email, no email-based linking, and disabled users. `/api/v1/me` returns only the authenticated caller's account.

**Why separate these steps:** Token verification and user provisioning are related, but doing them separately makes it easier to see where identity trust ends and application access begins.

**Likely changes:** Backend authentication adapter, account mapping, configuration, and checks.

**Dependencies / risks:** Live sign-in requires an Auth0 tenant and API audience. Record how to obtain and configure the issuer/domain, audience, callback URL, logout URL, and frontend origin for local development. The owner supplies tenant-specific values; keep secrets and tenant settings out of source control.

### 3d. Harden the shared API boundary and architecture (complete)

Separate token verification, account provisioning, and HTTP response handling. Add the shared problem response and request ID contract, explicit CORS configuration, 64 KiB JSON request limit, configurable in-process IP/account limits, and privacy-safe structured request logs. Reconcile status and API documentation with the implementation; keep private domain unit tests beside the code and group auth/account test files by responsibility.

**Verify / done:** Regression coverage checks response schemas, request IDs, readiness errors, CORS allow/deny and preflight, body-size boundaries, IP/account rate limits, `Retry-After`, and existing auth/account/schema behavior. Run backend format, Clippy, and tests against the disposable database; frontend build/lint; and OpenAPI lint. The in-process limiter is single-process only and trusts direct peer IP addresses, not forwarded headers.

## Milestone 4 — Build the protected API

### 4a. Implement categories

**Implementation status: complete.** Category, transaction, and summary routes are implemented and PostgreSQL-backed route acceptance checks pass. Transaction category names snapshot the category name at transaction create/update; later renames and soft deletes do not rewrite the snapshot.

Add category listing, creation, update, and soft deletion, always scoped to the authenticated user.

**Verify / done:** Checks cover validation, duplicate names, ownership, and missing or other-user records.

### 4b. Implement transactions

Add transaction creation, listing, retrieval, update, and soft deletion, including cursor pagination and checks that an assigned category is both caller-owned and active.

Decision: a transaction keeps the category name captured at transaction create/update; later category renames and soft deletes do not rewrite it. On transaction create/update, the category ID and corresponding snapshot are written atomically.

**Learn:** Every query derives the owner from the authenticated identity. The client never chooses or supplies its owner ID. Missing and other-user records return the same 404 response.

**Verify / done:** Checks cover the API contract, validation, pagination, atomic writes, and cross-user access attempts.

### 4c. Implement summaries

Add inclusive UTC date-range summaries, grouped by currency.

**Learn:** Amounts in different currencies stay separate unless a deliberate conversion feature is added.

**Verify / done:** Checks cover date limits and confirm totals are never combined across currencies.

**Why this order:** Categories are simpler and transactions can refer to them; reports depend on transaction data.

**Likely changes:** Backend routes, business logic, persistence queries, errors, and API checks.

**Dependencies / risks:** PostgreSQL-backed checks are required to verify database-enforced isolation.

## Milestone 5 — Connect the frontend

**Implementation status: complete.** The frontend uses Auth0's React SDK with memory-only token caching, requests the configured API audience, and provides overview, category, and transaction screens. Live end-to-end acceptance still requires the owner's Auth0 tenant and persistent database and is tracked in Milestone 6.

### 5a. Add sign-in and API connection

Configure the Auth0 React SDK and make authenticated API requests. Configure explicit CORS for the local frontend origin before making the browser request; allow only the required origins, methods, and headers, with no wildcard or credentials. Frontend settings and local startup steps are in `docs/frontend-setup.md`.

**Learn:** The SDK keeps access tokens in memory as specified by the project's authentication policy.

**Verify / done:** The frontend builds and, with Auth0 configured, can sign in and reach a protected API route.

### 5b. Add category and transaction screens

Build category and transaction screens using the implemented API, including create, list, update, and soft delete. Support transaction pagination and show the saved category name consistently with the snapshot rule chosen in Milestone 4. The implementation is complete.

**Learn:** Keep amounts as decimal strings in the browser; converting them to JavaScript numbers can lose precision.

**Verify / done:** With Auth0 and the persistent PostgreSQL database configured, create, view, update, and soft-delete categories and transactions through the UI. Check validation, loading/error states, pagination, and that decimal amounts stay strings end to end.

### 5c. Add the summary view

Show date-filtered totals with each currency listed separately. The implementation is complete.

**Verify / done:** The UI displays the API summary without combining unlike currencies.

**Why after the API:** The frontend can follow actual request and response behavior instead of relying on guesses.

**Likely changes:** `frontend/src/`, Auth0 and API configuration, forms, and basic screens.

**Dependencies / risks:** Live integration requires Auth0 callback and origin settings. Advanced filtering and visual polish can wait.

## Milestone 6 — Complete acceptance checks and update documentation

### 6a. Complete the remaining operational baseline

The shared API CORS, request-size, rate-limit, request-ID, structured-log, liveness, and readiness behavior is implemented in Milestone 3d. Complete deployment-specific production configuration, query timeouts, monitoring/alerts, backup and restore procedures, and CI dependency/secret checks when deployment is in scope. Keep the local implementation provider-neutral.

**Learn:** Liveness checks whether the process is running; readiness checks whether it can serve requests with required dependencies available.

### 6b. Run acceptance checks and document status

Run the local stack using the persistent PostgreSQL setup and the documented Auth0 settings. Require a configured disposable PostgreSQL database when running schema integration checks; a skipped database test does not count as a pass. Check the documented security and financial-integrity cases, then update README, architecture, implementation plan, and related setup instructions to describe what works and how to configure it.

**Verify / done:** Full-stack acceptance results, prerequisites, automated checks, and manual checks are documented accurately. Any untested scenarios are explicitly identified rather than reported as passing.

**Public-launch requirements:** HTTPS, managed secrets, monitoring, tested backups, and a defined data export/deletion/retention policy remain necessary before public launch.

## Milestone 7 — Prepare for deployment readiness

**Scope: preparation only.** This milestone prepares the project for a future deployment decision. Do not deploy the application, provision cloud resources, change production settings, or select hosting/CI providers without the owner's decision. Keep the plan provider-neutral.

### 7a. Map deployment decisions and prerequisites

Document the open choices and constraints for application hosting, managed PostgreSQL, CI, domain and HTTPS, Auth0 production origins/callbacks, and secret management. Compare candidate approaches and their tradeoffs without making provider selections on the owner's behalf.

### 7b. Create a deployment-readiness checklist

Prepare a checklist covering production configuration and query timeouts, HTTPS and managed secrets, CORS and Auth0 production settings, privacy-safe monitoring and alerts, database backup and restore rehearsal, CI dependency and secret scanning, release/rollback preparation, and the data export/deletion/retention policy. Identify prerequisites and decisions that require owner input.

**Deliverable:** A reviewed, provider-neutral deployment-readiness document and an updated implementation plan describing unresolved decisions. No production deployment or cloud resource changes are included.

**Verify / done:** Readiness requirements, open decisions, and owner-dependent prerequisites are documented clearly enough to plan a later implementation/deployment milestone.

## Working approach

- Explain each concept before or as it is used; keep changes small enough to review.
- At the end of every milestone, review README.md, ARCHITECTURE.md, and IMPLEMENTATION_PLAN.md and update them when needed, along with any relevant setup or contract documents.
- Offer a focused PowerShell exercise when doing it yourself helps the owner learn without materially slowing progress. Routine setup can be done directly and then explained.
- Keep provider authentication separate from financial domain rules, and wait to integrate the frontend until API behavior is implemented.
- Hosting and CI provider can wait. Account export, deletion, and retention policy must be settled before public launch.

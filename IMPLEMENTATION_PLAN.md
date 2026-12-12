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
- **Next: Milestone 2.** Implement decimal-safe money and currency rules, then the PostgreSQL schema and migrations as described below.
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

### 2a. Add amount and currency rules

Implement decimal-safe amounts, supported currency codes, currency-specific precision, and documented bounds.

**Learn:** Decimal types avoid the small representation errors that binary floating-point can introduce. Currency precision determines how many fractional digits an amount may have.

**Verify / done:** Checks cover valid and invalid amounts, precision, bounds, and unsupported currencies.

### 2b. Add the PostgreSQL schema

Create migrations for users, external identities, categories, and transactions, including ownership constraints, uniqueness, and soft deletion.

**Learn:** A database constraint is a rule PostgreSQL enforces even if application code makes a mistake. Composite foreign keys can prevent one user's transaction from referring to another user's category.

**Verify / done:** Migrations run against PostgreSQL; checks cover uniqueness, cross-user relationships, and atomic writes.

**Why this milestone comes before API features:** Authentication and routes depend on a sound financial model and tenant-safe storage.

**Likely changes:** Backend domain and database modules, a versioned currency list, and SQLx migrations.

**Dependencies / risks:** PostgreSQL is needed for database verification. Record the currency list's source and version when adding it.

## Milestone 3 — Add Auth0 authentication

### 3a. Validate API access tokens

Implement the authentication boundary, including token signature and claim validation, bounded JWKS caching, refresh, and failure behavior.

**Learn:** A JWT is a signed statement from the identity provider. The API checks that it is authentic and intended for this API before trusting its identity.

**Verify / done:** Checks cover invalid signature, issuer, audience, expiry, and key refresh or outage cases.

### 3b. Map identities to application users

Map the verified issuer and subject to an internal user UUID. Provision first-time users atomically and reject disabled accounts.

**Learn:** Auth0 identifies the person externally; the app's internal UUID is used for its own authorization and data ownership.

**Verify / done:** Checks cover first-time provisioning, existing identity lookup, and disabled users.

**Why separate these steps:** Token verification and user provisioning are related, but doing them separately makes it easier to see where identity trust ends and application access begins.

**Likely changes:** Backend authentication adapter, account mapping, configuration, and checks.

**Dependencies / risks:** Live sign-in requires Auth0 tenant and API audience settings. Keep secrets and tenant-specific values out of source control.

## Milestone 4 — Build the protected API

### 4a. Implement categories

Add category listing, creation, update, and soft deletion, always scoped to the authenticated user.

**Verify / done:** Checks cover validation, duplicate names, ownership, and missing or other-user records.

### 4b. Implement transactions

Add transaction creation, listing, retrieval, update, and soft deletion, including cursor pagination and category ownership checks.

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

### 5a. Add sign-in and API connection

Configure the Auth0 React SDK and make a basic authenticated API request.

**Learn:** The SDK keeps access tokens in memory as specified by the project's authentication policy.

**Verify / done:** The frontend builds and, with Auth0 configured, can sign in and reach a protected API route.

### 5b. Add category and transaction screens

Build basic forms and views for categories and transactions using the implemented API.

**Learn:** Keep amounts as decimal strings in the browser; converting them to JavaScript numbers can lose precision.

**Verify / done:** With Auth0 and PostgreSQL configured, create and view categories and transactions through the UI.

### 5c. Add the summary view

Show date-filtered totals with each currency listed separately.

**Verify / done:** The UI displays the API summary without combining unlike currencies.

**Why after the API:** The frontend can follow actual request and response behavior instead of relying on guesses.

**Likely changes:** `frontend/src/`, Auth0 and API configuration, forms, and basic screens.

**Dependencies / risks:** Live integration requires Auth0 callback and origin settings. Advanced filtering and visual polish can wait.

## Milestone 6 — Complete acceptance checks and update documentation

### 6a. Add the operational baseline

Implement configured CORS, request limits, privacy-safe logs, health routes, rate limits, and typed startup configuration as documented.

**Learn:** Liveness checks whether the process is running; readiness checks whether it can serve requests with required dependencies available.

### 6b. Run acceptance checks and document status

Check the documented security and financial-integrity cases, then update the README to describe what works and how to configure it.

**Verify / done:** The local MVP acceptance checks pass, and documentation accurately reflects the implementation.

**Public-launch requirements:** HTTPS, managed secrets, monitoring, tested backups, and a defined data export/deletion/retention policy remain necessary before public launch.

## Working approach

- Explain each concept before or as it is used; keep changes small enough to review.
- Offer a focused PowerShell exercise when doing it yourself helps the owner learn without materially slowing progress. Routine setup can be done directly and then explained.
- Keep provider authentication separate from financial domain rules, and wait to integrate the frontend until API behavior is implemented.
- Hosting and CI provider can wait. Account export, deletion, and retention policy must be settled before public launch.

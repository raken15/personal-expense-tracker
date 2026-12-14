# Architecture review

**Status:** Updated 2026-12-14 after implementing the review findings.

## Assessment

The modular monolith remains appropriate for the local MVP. The API separates configuration, Auth0/JWKS validation, account provisioning, HTTP routing, rate limits, and domain rules. No architecture redesign is indicated.

## Findings addressed

- ADR and project status text now distinguishes implemented PostgreSQL constraints, identity isolation, Auth0 validation, and shared API controls from category, transaction, report, and frontend features that remain planned.
- `/api/v1/me` and readiness failures use the documented problem response contract, with a server-generated request ID returned in the response header and body.
- The OpenAPI description now models health routes at the root and API routes under `/api/v1`, with error media types and statuses aligned to current handlers.
- CORS uses an explicit origin allow-list, JSON request bodies are limited to 64 KiB, rate limits are applied by peer IP and account, and request logs use structured JSON without sensitive request data.
- Auth token verification and account provisioning have separate module boundaries. Money unit tests remain alongside the private domain behavior; auth and account tests are separated by responsibility.
- Currency support remains based on the checked-in SIX ISO 4217 snapshot. PostgreSQL uses unconstrained `NUMERIC` with explicit checks so precision is rejected before typmod rounding.

## Limits and remaining work

- Rate limits are process-local and do not coordinate across replicas. IP keys use the direct peer address; forwarded headers are not trusted without a deployment-specific proxy policy.
- The category, transaction, and report APIs and frontend flows remain future work. Their handlers must use the shared error, request ID, CORS, body-size, and rate-limit policies.
- Production still requires TLS, managed secrets, monitoring, backup and restore procedures, CI security checks, and a data export/deletion/retention policy. Hosting and CI vendors remain open by design.

## Outcome

The reviewed architecture aligns with the global development principles: focused responsibilities, explicit interfaces, and a simple deployment shape. The current implementation has a clear path to the remaining MVP capabilities without speculative services or a schema redesign.

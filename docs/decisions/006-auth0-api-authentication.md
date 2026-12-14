# ADR 006: Auth0 API Authentication

- **Status:** Accepted
- **Date:** 2026-12-11

## Decision
Use Auth0 for MVP authentication. React uses Auth0 React SDK with Authorization Code + PKCE, in-memory token cache, and API audience. It sends API access tokens only in Authorization Bearer headers. No native Rust credentials, application cookie sessions, localStorage, or app-managed refresh tokens.

Axum validates JWT signature with the configured Auth0 issuer's JWKS and checks fixed algorithm, issuer, audience, expiration, not-before when present, and non-empty subject. It maps exact (issuer, subject) to an internal user. Provider-specific code stays behind an authentication boundary; domain/data use internal IDs. Auth0 authenticates; API and PostgreSQL enforce authorization and ownership. Okta is not in MVP.

Email and email_verified claims are not required. Email is optional profile data, not identity key; no email-based account linking. First valid identity provisioning is atomic. Disabled accounts are denied every request. No user-managed linking or hard delete in MVP; retention/deletion policy is required before public launch.

JWKS keys are cached for a bounded interval; unknown kid triggers one rate-limited refresh and one retry. Network requests have bounded timeout/size. Fail closed when token cannot be verified. CORS is explicit-origin, no wildcard or credentials. Bearer transport needs no application CSRF token. See docs/authentication.md for browser lifecycle, rate limits, and failure details.

## Consequences
Managed authentication avoids password infrastructure but requires correct token validation, key operations, deployment configuration, and independent application authorization. Auth0 tenant/domain, API audience, callback/logout URLs are per-environment configuration. Exact maintained SDK/crate choices and resolved versions are selected at project initialization and committed in lockfiles.

## Implementation status
Implemented for Auth0 RS256/JWKS verification, exact issuer-subject mapping, account provisioning, and `/api/v1/me`. Browser SDK integration remains planned with the frontend milestone.

# Authentication implementation notes

Current MVP: Auth0 authenticates; React obtains API access tokens; Rust/Axum validates them; API maps the verified exact (issuer, subject) pair to an internal user. Auth0 identities are not application user IDs. Authorization and tenant isolation belong to the app.

## Browser and token policy
Use Auth0 React SDK with Authorization Code Flow + PKCE. Request an access token for the configured API audience and send only in Authorization: Bearer. SDK in-memory cache; no localStorage/sessionStorage, cookies, URL/body tokens, or app-managed refresh tokens. Use SDK silent token acquisition while its Auth0 session permits; if acquisition fails or expires, require interactive login. Logout clears app SDK state and redirects through Auth0. Configure exact callback/logout/web origins per environment. Production requires HTTPS.

CORS uses `API_ALLOWED_ORIGINS` as an explicit comma-separated frontend origin allow-list, methods GET/POST/PATCH/DELETE/OPTIONS, headers Authorization and Content-Type, no credentials and no wildcard. An empty or unset list denies cross-origin browser access. Bearer-header transport has no application CSRF token. Request bodies are capped at 64 KiB.

## Claims and account policy
Validate fixed allowed signing algorithm, signature, exact issuer, API audience, exp, nbf if present, and non-empty sub. Do not require email or email_verified claims: email is optional profile data, not an identity key; verification is not an MVP gate. Store optional normalized email with uniqueness when present. Never link identities by matching email. Exact issuer+subject is the sole external identity key.

On first valid identity, create internal user and identity mapping atomically. An account is active by default. Disabled internal users are denied on every request. No user-driven account linking or hard deletion in MVP. Auth0 identity deletion does not delete financial data. Before public launch, product owner must define deletion request, retention, and export policy.

## JWT key operations
Use configured HTTPS issuer discovery/JWKS endpoint. Cache keys for bounded duration; on unknown kid do one rate-limited refresh and retry once. Support key rotation overlap. Bound network timeout and response size. Fail closed if no valid key or issuer is unavailable; return generic 401 for unverifiable token and 503 only when provider outage prevents key resolution for an otherwise unknown key. Never log tokens or claims containing personal data.

## Abuse and tests
Rate limit API requests by direct peer IP and authenticated account: configurable defaults are 120 requests/minute and 30 writes/minute via `API_RATE_LIMIT_PER_MINUTE` and `API_WRITE_RATE_LIMIT_PER_MINUTE`; return 429 and `Retry-After`. The limiter is process-local and does not share quotas across replicas. Do not trust forwarded-IP headers until deployment identifies trusted proxies. Configure Auth0 tenant protections for login abuse. Test claims, expiration, audience, issuer, subject mapping, disabled account, JWKS cache/rotation/outage, CORS, body limits, rate limits, and cross-user access.

Auth0 tenant/domain, API audience, exact callback/logout URLs and secret values are deployment configuration, not unresolved architecture. Keep them out of source. Exact SDK/crate versions are selected and locked when projects are initialized. See api-contract.md and testing-security-operations.md.

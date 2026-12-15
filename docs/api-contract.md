# API Contract (MVP)

JSON API under `/api/v1`; HTTPS in production. Implemented: `GET /api/v1/me`, protected category and transaction routes, protected currency summary, `GET /health/live`, and `GET /health/ready`. Protected routes require `Authorization: Bearer` Auth0 access tokens. Validate signature, configured issuer/audience, expiry, `nbf` when present, and subject. The browser uses the Auth0 React SDK with in-memory tokens; no app cookie or localStorage. Derive internal user from verified issuer+subject; never accept owner IDs. Return 401 for invalid auth and 404 for absent or another user's resource.

Routes:
- GET /health/live; GET /health/ready (database check, generic 503).
- GET /api/v1/me.
- GET/POST /api/v1/categories; PATCH/DELETE /api/v1/categories/{id}; soft delete.
- GET/POST /api/v1/transactions; GET/PATCH/DELETE /api/v1/transactions/{id}; soft delete.
- GET /api/v1/transactions?limit=50&cursor=... newest first by occurred_at DESC,id DESC; limit 1..100. The response includes `items`, `next_cursor`, and `total_count`, the count of the caller's active transactions independent of the cursor.
- GET /api/v1/reports/summary?from=YYYY-MM-DD&to=YYYY-MM-DD; inclusive UTC dates, max 366 days, totals grouped by currency.

Transaction body: {"kind":"expense","amount":"12.34","currency":"USD","occurred_at":"2026-12-12T10:30:00Z","category_id":"uuid","description":"Lunch"}. kind income|expense. Amount positive decimal string, max 12 integer digits and currency minor unit precision (up to 3); reject excess scale. Category must be caller-owned and active. Description max 500 Unicode scalar values. Return decimal string, never JSON number.

Category names are trimmed, normalized to Unicode NFC, and limited to 80 Unicode scalar values. Active names are unique per user without regard to case. Transaction `category_name` is a snapshot from creation or update; renaming or deleting a category leaves earlier transaction names unchanged. Summary date ranges are inclusive UTC dates, at most 366 days; income, expenses, and net are returned separately for each currency.

Errors use `application/problem+json` with stable fields `type`, `title`, `status`, `code`, and `request_id`; `detail` and `field_errors` are optional. The API generates a UUID request ID and returns it in `X-Request-ID` and in problem bodies. Statuses: 400 malformed, 401 auth, 403 policy, 404 absent/not-owned, 405 method not allowed, 409 conflict, 413 body >64 KiB, 415 unsupported content type, 422 validation, 429 with `Retry-After`, 500 generic, 503 unavailable. Never expose SQL, stack, provider responses, secrets, or financial data.

Currency is supported uppercase ISO 4217 alpha-3 from a versioned allow-list. CORS permits only configured explicit origins, methods GET/POST/PATCH/DELETE/OPTIONS, and Authorization/Content-Type headers; no wildcard or credentials. An unset origin list denies browser cross-origin access. API limits are 64 KiB per request body; in-process rate limits default to 120 requests/minute per IP and account and 30 writes/minute, with `Retry-After` on 429. IP limits use the direct peer address; forwarded headers are not trusted. Bearer headers need no CSRF token. Changes are additive within v1; breaking changes require a new version. OpenAPI 3.1 belongs at docs/openapi.yaml.

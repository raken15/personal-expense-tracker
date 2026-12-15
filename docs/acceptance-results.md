# Live Acceptance Results

**Status:** Closed; owner-reported live checks recorded
**Date:** 2026-12-15

## Prerequisites and startup

- The local PostgreSQL service `postgresql-x64-19` was running.
- Auth0 SPA settings were configured for the local frontend origin, and sign-in succeeded.
- Start the API from `backend` with `cargo run --locked --bin personal-expense-tracker-api`.
- Start Vite from `frontend` with `npm run dev`; the tested origin was `http://127.0.0.1:5173`.

Do not use the persistent product database for cleanup-capable automated integration tests. The manual checks below used the signed-in local account.

## Automated verification

| Check | Result |
| --- | --- |
| `cargo fmt --check` | Passed before this continuation, as reported by the owner. |
| `cargo clippy --locked --all-targets -- -D warnings` | Passed before this continuation, as reported by the owner. |
| `cargo test --locked` | Passed before this continuation: 18 unit tests and 3 PostgreSQL integration tests, as reported by the owner. |
| Focused backend verification | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test protected_api_tests` passed. The integration test passed against the dedicated `personal_expense_tracker_test` database and verified owner-scoped active counts across cursor pages, exclusion of other owners, and exclusion of a soft-deleted transaction. |
| Frontend lint and build | Passed before this continuation, as reported by the owner; rerun after both summary-error and pagination changes with `npm --prefix frontend run lint` and `npm --prefix frontend run build`, both passed. |
| OpenAPI lint | `npx --yes @redocly/cli lint docs/openapi.yaml` passed with the existing optional missing-license warning. |

## Manual browser checks

Earlier results supplied by the owner:

- Auth0 SPA sign-in succeeded; authenticated category, transaction, and summary API calls returned HTTP 200 after the JWKS initialization fix.
- Category creation, duplicate rejection (`Conflict`), and rename worked.
- A USD expense of `12.34` was created. Its saved category-name snapshot remained unchanged after category rename and soft deletion.
- The USD summary showed net `-12.34`; EUR remained separate. Editing the EUR amount from `5.67` to `6.78` changed only EUR totals.

Checks performed during this continuation:

| Check | Observed result |
| --- | --- |
| USD amount with excess precision (`1.234`) | UI showed `Unprocessable Entity`; no `USD 1.234` transaction appeared. |
| Unsupported currency (`ZZZ`, amount `1.00`) | UI showed `Unprocessable Entity`; no `ZZZ 1.00` transaction appeared. |
| Reversed summary date range (`2026-12-16` through `2026-12-15`) | Initially, clicking Update showed no message. After adding error handling for summary requests, it showed `Unprocessable Entity`; the existing summary remained visible. |
| Sign out and sign back in | Sign-out returned to the welcome/sign-in screen; signing in again succeeded and the overview loaded. |
| First-page transaction range and controls | The Transactions screen showed `Showing 1–2 of 2 transactions`. After the arrow-label correction, the owner confirmed `← Older` on the left and `Newer →` on the right. |
| Pagination with normal page size | Owner reported successful navigation across 2 pages with 25 transactions at the normal page size of 20; behavior was as expected. |
| Pagination navigation with temporary page size 3 | Owner accepted successful navigation across 3 pages with 8 transactions. The normal 20-row page size was restored after the check. |
| Delete first and last row on a later page | Owner reported going to page 2 and deleting both the top and bottom rows; both behaved correctly in all aspects. |
| Invalid transaction datetime input | Owner reported trying invalid day, month, year, hour, and minute values. Browser controls prevented invalid values from being entered and did not accept or normalize them; this confirms client-side validation, not API validation. |

## Remaining notes

The owner confirmed cleanup of the previously noted five `TEMP PAGINATION` transactions completed successfully. No account data was accessed or changed for this documentation update. Production deployment, monitoring/alerts, backup and restore, and CI security automation remain outside this local acceptance close-out; see [testing, security, and operations acceptance](./testing-security-operations.md).

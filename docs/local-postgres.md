# Local PostgreSQL setup (Windows)

The API uses a native PostgreSQL service. Data is stored by PostgreSQL and is independent of API restarts. Docker and WSL are not required.

## Create local roles and database

Run PowerShell as a PostgreSQL administrator, from the repository root. This invokes `psql` against the maintenance database and reads the SQL setup script. The script prompts for passwords and creates a migration login, a restricted runtime login, and a persistent application database.

```powershell
psql -U postgres -d postgres -f .\backend\scripts\setup-local-postgres.sql
```

If the PostgreSQL administrator is not named `postgres`, replace `-U postgres` with that administrator's login. Keep the prompted passwords in a local password manager. Do not put them in this repository.

Copy `backend/.env.example` to `backend/.env` and replace both URL passwords. The API reads `DATABASE_URL`; the migration command reads `MIGRATION_DATABASE_URL`. Keep the two roles separate. The migration role owns the database and applies schema changes. The runtime role can connect and select, insert, and update application rows, but cannot alter the schema or hard-delete financial records. Migration grants are applied conditionally when the runtime role exists.

Passwords containing URL-reserved characters must be percent-encoded in connection URLs. `.env` is ignored by Git.

## Run migrations and API

From `backend`:

```powershell
cargo run --locked --bin migrate
cargo run --locked --bin personal-expense-tracker-api
```

The migration runner only accepts `MIGRATION_DATABASE_URL`. The API requires `DATABASE_URL`, uses a pool capped at eight connections, and listens on `127.0.0.1:3000` by default. Configure `AUTH0_ISSUER` and `AUTH0_AUDIENCE` together to enable Auth0 protected routes. Issuer must be the exact HTTPS issuer URL, including its trailing slash. Set `API_ALLOWED_ORIGINS` to comma-separated local frontend origins; if unset, browser cross-origin requests are denied. Rate limits default to 120 requests/minute per IP and account and 30 writes/minute; override with `API_RATE_LIMIT_PER_MINUTE` and `API_WRITE_RATE_LIMIT_PER_MINUTE`. The limiter is process-local and trusts only the direct peer IP. Tenant-specific settings and secrets must not be committed.

`GET /health/live` reports process liveness. `GET /health/ready` runs a database query and returns 503 when PostgreSQL cannot be reached. A local API can run without Auth0 configured for database development; `/api/v1/me` reports service unavailable until both Auth0 settings are supplied.

## Verify persistent storage

After creating the database and applying migrations, run these commands from an elevated PowerShell. `psql` connects with the runtime role, inserts a verification row into the existing `app_users` table, and reads it back; then restart the Windows service and read the same row again. PowerShell prompts for the local runtime password rather than putting it in command history.

```powershell
psql -W -h localhost -U expense_tracker_runtime -d personal_expense_tracker -c "INSERT INTO app_users (id) VALUES ('00000000-0000-4000-8000-000000000003') ON CONFLICT (id) DO UPDATE SET updated_at = now(); SELECT id, status FROM app_users WHERE id = '00000000-0000-4000-8000-000000000003';"
Restart-Service postgresql-x64-19
psql -W -h localhost -U expense_tracker_runtime -d personal_expense_tracker -c "SELECT id, status FROM app_users WHERE id = '00000000-0000-4000-8000-000000000003';"
```

After confirming the row survived the service restart, remove the verification user with the migration role:

```powershell
psql -W -h localhost -U expense_tracker_migrator -d personal_expense_tracker -c "DELETE FROM app_users WHERE id = '00000000-0000-4000-8000-000000000003';"
```

`-W` prompts for the migration role password. This command can be run from any directory.

## Integration database

This section is only needed when you choose to run the PostgreSQL integration test with `cargo test`. It is not needed to run the API or complete the persistent-storage restart check above.

The integration test applies migrations and inserts and removes fixture rows. Give it its own disposable database; never point it at `personal_expense_tracker`.

First create a separate test database owned by the migration role. Replace `YOUR_EXISTING_PG_USER` with the administrator account you used for local setup:

```powershell
psql -W -U YOUR_EXISTING_PG_USER -d postgres -c "CREATE DATABASE personal_expense_tracker_test OWNER expense_tracker_migrator;"
```

Then run the tests from `backend`:

```powershell
cargo test --locked
```

The tests load `backend/.env`, use `MIGRATION_DATABASE_URL` credentials, and explicitly connect to `personal_expense_tracker_test`; they do not use the runtime `DATABASE_URL`. The migration role must own the test database so the tests can apply migrations and clean up fixture rows. Cargo and IDE test runners can run the checks without a separate environment-variable command. The disposable test database must exist before running them.

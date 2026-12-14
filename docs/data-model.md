# Data Model and Persistence Contract

PostgreSQL schema; constraints are authoritative. UUIDs generated in application. The initial SQLx migration is `backend/migrations/20261213000100_initial_schema.sql`.

```mermaid
erDiagram
 APP_USERS ||--o{ EXTERNAL_IDENTITIES : maps
 APP_USERS ||--o{ CATEGORIES : owns
 APP_USERS ||--o{ TRANSACTIONS : owns
 CATEGORIES o|--o{ TRANSACTIONS : classifies
 APP_USERS { uuid id PK; text email_normalized UK; text status; timestamptz created_at }
 EXTERNAL_IDENTITIES { uuid id PK; uuid user_id FK; text issuer; text subject }
 CATEGORIES { uuid id PK; uuid user_id FK; text name; text name_normalized; timestamptz deleted_at }
 TRANSACTIONS { uuid id PK; uuid user_id FK; uuid category_id; text category_name_snapshot; text kind; numeric amount; text currency; timestamptz occurred_at; timestamptz deleted_at }
```

app_users has internal UUID, active|disabled status, nullable normalized unique email. Email is profile data, never identity key or required claim. external_identities has user FK RESTRICT and exact unique (issuer,subject); no email-based account linking. categories has owner NOT NULL, trimmed NFC name 1..80 chars, active-name uniqueness per owner, UNIQUE(id,user_id), soft deletion. transactions has owner NOT NULL, kind income|expense, positive amount, supported currency, timestamps, description <=500, soft deletion, UNIQUE(id,user_id). Composite FK (category_id,user_id) REFERENCES categories(id,user_id) prevents cross-user links. Category ID and its name snapshot are both nullable together. Index transaction list by owner, occurred_at DESC,id DESC.

Every query and mutation scopes by authenticated internal user; mutation filters both ID and owner and maps no match to 404. Never accept owner from client. PostgreSQL RLS is out of MVP; scoped queries and composite constraints are mandatory. A transaction stores the category name captured when created or updated; later category rename or soft deletion does not alter that snapshot. Category lookup and transaction write happen in one database transaction and require an active category owned by the caller.

Money: PostgreSQL unconstrained NUMERIC with CHECK constraints for range (0.001..999999999999.999) and maximum scale 3, Rust decimal type, JSON decimal strings. This has the same allowed values as NUMERIC(15,3), but the column must not declare a scale: PostgreSQL rounds to a declared NUMERIC scale before CHECK constraints run. Enforce ISO 4217 minor-unit exponent (0/2/3); reject excess precision; never silently round. Future calculations specify rounding and use half-even at the boundary. No mixed-currency arithmetic or conversion. The checked-in currency data is `backend/src/currency/iso4217-2026-09-17.json`, derived from `docs/iso4217-list-one.xml`.

Timestamps are UTC timestamptz. Deletes are soft. Disablement blocks access; Auth0 deletion does not cascade records. Account deletion/retention policy required before public launch. Use ordered forward-only SQLx migrations; review each, transaction where supported, document recovery, never edit applied migrations. Category assignment and transaction+snapshot writes are atomic.

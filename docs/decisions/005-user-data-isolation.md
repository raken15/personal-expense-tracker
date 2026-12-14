# ADR 005: User Data Isolation

- **Status:** Accepted
- **Date:** 2026-12-10

## Decision
Create an internal UUID user ID. Map external identities by exact (issuer, subject), never email. User-owned rows carry a NOT NULL internal user_id. Derive it from verified API identity and scope every read/write by it; never trust caller owner IDs. Use UNIQUE(id,user_id) and composite foreign keys such as (category_id,user_id) to prevent cross-user relationships. Every request checks account active status. Soft delete transactions and categories. PostgreSQL RLS is out of MVP; tenant-scoped queries and constraints are mandatory.

## Consequences
Email is optional profile data and not a JWT requirement. No automatic identity linking or cascading financial deletion. Account deletion/retention policy is required before public launch. Schema, indexes, lifecycle, and negative test criteria are in docs/data-model.md and docs/testing-security-operations.md.

## Implementation status
Implemented for internal identity mapping, account checks, database ownership constraints, and the current `/me` route. Category and transaction route-level owner scoping remains planned and must follow this decision.

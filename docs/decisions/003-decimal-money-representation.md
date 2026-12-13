# ADR 003: Decimal-Safe Monetary Values

- **Status:** Accepted
- **Date:** 2026-12-10

## Decision
Never use binary floating point for money. The MVP stores positive amounts paired with currency: PostgreSQL unconstrained NUMERIC with explicit range and scale checks (equivalent allowed range to NUMERIC(15,3)), a Rust decimal type, and JSON decimal strings. The database type must remain unconstrained because PostgreSQL rounds values to a declared NUMERIC scale before evaluating CHECK constraints. Range is 0.001 through 999999999999.999 before currency-specific scale. The amount must have no more fractional places than the currency's ISO 4217 minor-unit exponent (0, 2 or 3); excess scale is rejected, never silently rounded. Income/expense kind carries sign semantics. No mixed-currency arithmetic. Any future derived rounding must define its operation and use half-even at the boundary.

## Consequences
Keep this rule consistent in parsing, domain types, persistence constraints, API validation, and frontend state. A bounded unconstrained NUMERIC plus CHECK constraints is required to detect input scale before PostgreSQL coerces it. See docs/data-model.md and docs/api-contract.md for the contract.

## Implementation status
Implemented in Milestone 2; see backend/src/domain/money.rs and the initial migration. The storage type intentionally uses unconstrained NUMERIC with checks rather than a NUMERIC typmod so PostgreSQL cannot silently round excess scale before validation.

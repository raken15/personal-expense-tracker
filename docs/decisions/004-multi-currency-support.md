# ADR 004: Multi-Currency Without MVP Conversion

- **Status:** Accepted
- **Date:** 2026-12-10

## Decision
Store an uppercase supported ISO 4217 alpha-3 code with each amount. The application uses a checked-in, versioned allow-list and rejects unsupported or obsolete codes. Currency is not a separate user-editable record or MVP reference table. Reports group totals by currency; never combine unlike currencies. Conversion, exchange rates, and converted reports are out of scope.

## Consequences
The allow-list and minor-unit exponent govern validation. See docs/data-model.md and docs/api-contract.md.

## Implementation status
Implemented in Milestone 2 as a checked-in list derived from the SIX ISO 4217 List One XML published 2026-09-17. Only currency entries with 0, 2, or 3 minor-unit digits are supported; funds, entries without a minor unit, and codes with four-digit precision are excluded. The application and database constraints use the same versioned currency/precision set.

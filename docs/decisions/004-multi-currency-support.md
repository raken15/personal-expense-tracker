# ADR 004: Multi-Currency Without MVP Conversion

- **Status:** Accepted
- **Date:** 2026-12-10

## Decision
Store an uppercase supported ISO 4217 alpha-3 code with each amount. The application uses a checked-in, versioned allow-list and rejects unsupported or obsolete codes. Currency is not a separate user-editable record or MVP reference table. Reports group totals by currency; never combine unlike currencies. Conversion, exchange rates, and converted reports are out of scope.

## Consequences
The allow-list and minor-unit exponent govern validation. See docs/data-model.md and docs/api-contract.md.

## Implementation status
Planned; currency validation and reporting are not implemented.

# ADR 002: Authentication Approach

- **Status:** Superseded by [ADR 006](006-auth0-api-authentication.md)
- **Date:** 2026-12-10

## Context

The initial design proposed application-managed credentials and native Rust server-side sessions. The project later chose a managed identity provider for MVP authentication.

## Historical decision

The original proposal was to implement native Rust authentication with server-side sessions and secure cookies. That proposal is retained here as historical context only; it is not the current MVP authentication design.

## Current outcome

Use Auth0 for MVP authentication and validate API access tokens in the Rust/Axum backend, as specified in ADR 006. Authentication establishes a verified external identity. The application maps (`issuer`, `subject`) to an internal user record and remains responsible for authorization and strict user data ownership. Server-side sessions are not the primary MVP authentication mechanism.

## Implementation status

The historical session design was not implemented. The current Auth0 API validation and internal identity provisioning are implemented; browser SDK integration remains planned.

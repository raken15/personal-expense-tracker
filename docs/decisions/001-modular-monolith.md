# ADR 001: Modular Monolith

- **Status:** Accepted
- **Date:** 2026-12-10

## Context
The application is planned as a public multi-user financial service, but its first release has a focused scope and a small team. Authentication, financial correctness, and user data isolation are important without requiring independent service deployments.

## Decision
Build one deployable backend as a modular monolith using Rust, Axum, Tokio, SQLx, and PostgreSQL. Organize code around business capabilities and keep transport, application rules, domain behavior, and infrastructure concerns distinguishable.

## Consequences
The system has a simple deployment and operational shape while retaining internal boundaries that can be maintained as it grows. Modules share one process and database, so boundaries must be respected in code. Microservices and their operational costs are not part of the MVP.

## Implementation status
Implemented as one Rust/Axum API with separate configuration, authentication, account, API, rate-limit, and domain modules. Routes for categories, transactions, and reports remain planned.

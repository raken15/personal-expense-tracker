# Dependency and Repository Policy

Repository: backend Rust/Axum; frontend React/TypeScript/Vite; tests cross-cutting; docs contracts and ADRs; .github/workflows CI. OpenAPI source is docs/openapi.yaml. Keep secrets and generated artifacts out of version control.

No exact package versions are selected in planning docs. At initialization choose stable compatible upstream-supported releases and commit Cargo.lock and frontend lockfile. Pin Rust stable via rust-toolchain.toml; document supported Node LTS and package manager in package metadata.

Prefer maintained, permissively licensed packages with security response process and minimal features. Use established libraries for JWT/JWKS, SQLx/PostgreSQL, tracing, decimal math, and Auth0-supported React SDK. Never implement crypto primitives. Review dependency health at selection and before launch. CI uses frozen lockfile installs, format, lint, tests, dependency audit and secret scan. Upgrade in focused changes after changelog review. Verify current releases at implementation time; do not guess versions in architecture docs.

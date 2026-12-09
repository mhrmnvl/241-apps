# Security Standard

- `identity-service` owns accounts, login, sessions, roles, and permissions. Rust services only introspect Bearer tokens via `POST /auth/introspect` with `x-provisioning-token`.
- Introspection uses bounded SHA-256 caching (default TTL 30s) with single-flight coalescing and fails closed with `503 Service Unavailable` when `identity-service` is unreachable, times out, returns non-2xx, or sends invalid JSON.
- Authorization checks permission codes (`<module>.<action>`) only. `SUPER_ADMIN` bypass exists in `crates/platform-core/src/access_control.rs` alone; enforced by `scripts/check-guardrails.py`.
- Self-service routes (`/me/...`) use dedicated routes and `.read-own` permissions, scoped strictly to `AuthenticatedUser.user_id`.
- Inter-service endpoints validate `x-provisioning-token` with constant-time comparison (`subtle::ConstantTimeEq`).
- Single-school deployment: no `organizationId`. Never expose secrets or internal stack traces in responses.

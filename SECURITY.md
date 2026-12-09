# Security Policy

- Never commit secrets, `.env` files, private keys, server addresses, or personal data.
- Authentication introspects tokens against `identity-service` and fails closed with `503` when unreachable.
- Authorization checks permission codes only; `SUPER_ADMIN` bypass lives exclusively in `crates/platform-core/src/access_control.rs`.
- Report security issues privately to the MTs Persis 241 Al-Ikhlash maintainers.

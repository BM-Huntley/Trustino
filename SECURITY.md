# Security Policy

## Supported versions

Trustino is pre-1.0. Security fixes are applied to the latest released version only.

## Reporting a vulnerability

Please report security issues privately via GitHub's **"Report a vulnerability"** (Security →
Advisories) on this repository, rather than opening a public issue. We aim to acknowledge
reports within a few business days.

When reporting, include a description, reproduction steps, and the affected version. **Redact
credentials** (URIs, tokens) from any logs you attach.

## Notes for users

- **`verify=false` disables TLS certificate verification** and is insecure — use it only for
  development against clusters with self-signed certificates, never in production.
- Passwords are only sent over HTTPS; over plaintext, Trustino sends only the `X-Trino-User`
  header.
- Never commit credentials. Pass them via the connection URI or environment, not source code.

## Supply chain

- Rust dependencies are audited with `cargo deny` (advisories, licenses, bans, sources) in CI.
- Python dependencies are audited with `pip-audit` in CI.
- Dependabot keeps Cargo, pip, and GitHub Actions dependencies updated.
- For stricter hardening, pin GitHub Actions to commit SHAs (Dependabot will keep them current).

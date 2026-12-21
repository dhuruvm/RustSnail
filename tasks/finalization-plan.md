# Rust Snail Finalization Plan

## Objective
Turn the Rust Snail workspace into a professional, evidence-backed 1.0-style
release candidate while avoiding unsupported "fully production-ready" claims.
The final pass covers the red-team backlog, branding/package assets, CLI
polish, and user/developer documentation.

## Workstreams

1. **Security/runtime**
   - Enforce session expiry and reset expiry.
   - Bound login/reset abuse with a shared app limiter seam.
   - Protect state-changing logout and unsafe HTTP origins.
   - Use HTTPS-only cookies/HSTS in production.
   - Replace public database error text with generic responses.
   - Replace inline style CSP mismatch with external CSS.
   - Upgrade/verify SQLite and lockfile dependencies.

2. **CLI/package**
   - Keep Clap-native help and real scaffold/dry-run/force behavior.
   - Harden destination/symlink and recursive-copy behavior.
   - Add package metadata and OS icon assets.
   - Document installation and command behavior.

3. **Brand**
   - Extract a snail-only icon from the dark logo.
   - Provide PNG/ICO assets and usage guidance.

4. **Documentation**
   - Rewrite README for users and developers.
   - Add quickstart, architecture, configuration, security, deployment,
     troubleshooting, and release status.
   - Link red-team plan/report and finalization evidence.

5. **Verification**
   - Format/check/test/clippy.
   - Run local web smoke checks and headers.
   - Run dependency audit and document remaining advisories.
   - Run CLI help/scaffold collision/dry-run checks.
   - Keep generated build/databases out of source.


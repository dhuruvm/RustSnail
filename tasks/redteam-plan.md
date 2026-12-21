# Rust Snail Red-Team / Bug-Bounty Plan

## Scope
Authorized local assessment only: source in this workspace and local loopback
services started for this exercise. No public target, third-party service,
credential guessing, denial-of-service campaign, or destructive production
testing.

## Skills applied
- `using-agent-skills`: select and order applicable workflows.
- `security-and-hardening`: threat model, abuse cases, OWASP-oriented controls.
- `doubt-driven-development`: challenge assumptions and finding confidence.
- `test-driven-development`: require reproducible proof for conclusions.
- `debugging-and-error-recovery`: isolate, reproduce, and guard issues.
- `code-review-and-quality`: review correctness and maintainability.
- `code-simplification`: identify unnecessary exposure or complexity.
- `observability-and-instrumentation`: evaluate diagnostic and audit evidence.
- `source-driven-development`: verify Clap/Axum/Rust security behavior against
  official documentation.
- `performance-optimization`: characterize only bounded, local availability risk.
- `shipping-and-launch`: production-readiness and rollback gates.

## Trust boundaries
- Browser forms and headers: registration, login, logout, reset, post CRUD.
- Session and CSRF cookies.
- SQLite: SQLx parameters and migrations.
- Local filesystem: CLI scaffold, storage and derived paths.
- External process execution: CLI invokes Cargo and Rust toolchains.
- Configuration/environment: bind address, database URL, secret/config values.
- Dependencies and build/install scripts.

## Assets
- Password hashes and reset tokens.
- Session and CSRF identifiers.
- User PII and post ownership records.
- Admin-equivalent role data.
- SQLite availability and integrity.
- Source, release, and build supply chain.

## STRIDE matrix

| Boundary | Spoofing/Tampering | Repudiation | Information disclosure | DoS | Elevation |
|---|---|---|---|---|---|
| Auth/session | Session theft, cookie tampering, reset misuse | Missing security audit trail | Generic vs detailed errors | Login/reset floods | Privilege/ownership bypass |
| Browser posts | Missing CSRF, ownership tampering | No audit log | Error detail, sensitive headers | Oversized input | User updating/deleting others' posts |
| Password reset | Token reuse/expiry bypass | Reset without audit | Account enumeration | Reset flooding | Account takeover |
| SQLite | Migration tampering | Limited audit history | DB file/config exposure | Lock/overload | SQL injection |
| CLI | Destination traversal/symlink overwrite | No operation log | Stack traces/output disclosure | Recursive/deletion abuse | Force-overwrite |
| Supply chain | Dependency/build-script compromise | No provenance | Vulnerability disclosure | Yanked/broken lockfile | Malicious transitive code |

## Planned tests
1. Static review: secret patterns, unsafe code, SQL construction, filesystem
   operations, process execution, auth/session logic.
2. Dependency audit and lockfile health.
3. Live headers/cookies for security attributes.
4. 30 repeated local login attempts to verify no rate limiting.
5. Logout with no session/CSRF proof to verify state-changing CSRF exposure.
6. Session expiry/validity behavior.
7. Password-reset expiry and reuse behavior.
8. Ownership and role checks for update/delete.
9. Input/XSS/SQLi and error-response probes.
10. CLI help/scaffold collision/dry-run/force and recursive-copy scenarios.
11. CSP/UI runtime console reproduction.
12. Production-readiness review of deployment and observability gaps.

## Stop conditions
- Stop on any sign of third-party/external service impact.
- Stop if a test could exhaust shared machine resources; use bounded repeats.
- Do not access or modify data outside the local test database.
- Report uncertain findings separately rather than overclaiming.


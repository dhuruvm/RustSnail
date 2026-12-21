# Rust Snail — Local Red-Team / Bug-Bounty Final Report

**Assessment date:** 2026-12-21  
**Scope:** Local Rust Snail workspace and loopback example application only.  
**Status:** Defensive security assessment; no public or authorized external
target was tested.

## Executive summary

The project has a useful security foundation: parameterized SQLx queries,
Argon2 password hashing, HttpOnly session cookies, double-submit CSRF checks
on post mutation forms, ownership checks, basic security headers, and request
timeouts/request IDs. The assessed example is not yet safe to claim as
production-ready.

The highest-impact gaps are no authentication endpoint rate limiting, no
session-expiry enforcement, CSRF protection gaps on logout/register/login,
password-reset expiry/reuse semantics that are not enforced, cookie flags that
are weak for production/TLS, and a critical SQLite dependency advisory in the
lockfile. A CSP mismatch also prevents the application's inline UI styling,
which was reproduced in the browser console.

## Method and evidence

The plan in `tasks/redteam-plan.md` was used. Evidence collected:

- Earlier assessment: 251 locked dependencies scanned; `libsqlite3-sys 0.30.1`
  has RUSTSEC-2026-0459 (medium, solution >=0.39.0); `basic-toml 0.1.10`
  is reported unmaintained.
- Finalization audit: after upgrading SQLx to 0.9.1 and Askama to 0.16.1,
  the lockfile still resolves `libsqlite3-sys 0.30.1` and `basic-toml 0.1.10`
  through released SQLx/Askama dependency graphs. The advisory and
  unmaintained-package warning remain open; no patched SQLx/libsqlite3-sys
  graph was available from the configured registry at assessment time.
- Live `GET /`: `200`, security headers present, no `HSTS`.
- Login for missing account: `401`.
- Registration: `303`.
- Login response set session and CSRF cookies. Neither has `Secure`.
- Logout: `303` and deletion cookies, with no visible session/CSRF proof.
- 30 sequential failed logins all returned `401`; no throttle or lockout
  response was observed.
- Browser runtime console: CSP blocked inline style.
- Static source review: SQLx parameter binding is used for database values;
  no direct SQL string concatenation or `unsafe {}` in reviewed application
  paths was found.
- CLI: a real scaffold completed and Cargo metadata resolved.

## Findings

### RS-RT-01 — No authentication rate limiting or abuse controls

**Severity:** High  
**Status:** Reproduced locally  
**Affected:** login and password-reset endpoints

Thirty sequential login attempts for a nonexistent account all returned 401.
There is no shared or in-process rate limiter visible in the application.
Password-reset requests can also be repeatedly submitted.

**Impact:** Credential stuffing, password spraying, account-lock/resource abuse,
and reset flooding.

**Remediation:** Add per-IP/account limiter with shared multi-instance storage,
generic responses, backoff, and monitoring/alerts. Apply stricter limits to
login and reset; consider progressive challenge and audit events.

### RS-RT-02 — Session expiry is not enforced

**Severity:** High  
**Status:** Source-confirmed; requires dedicated time test

`current_session` selects a session but does not compare `expires_at` to the
current time. Sessions are currently created with `2099-01-01T00:00:00Z`, and
no server clock comparison is visible.

**Impact:** Expired or stale sessions may remain usable.

**Remediation:** Store a real RFC3339 UTC timestamp, compare it atomically
on session lookup, delete expired sessions, and rotate session identifiers
after privilege changes/password reset.

### RS-RT-03 — Logout is state-changing and lacks CSRF protection

**Severity:** Medium  
**Status:** Source-confirmed and live 303 reproduced

`POST /logout` deletes the session based on the cookie and does not require
the CSRF token or reject cross-site form submission.

**Impact:** Cross-site forms or redirects could log users out (availability
and workflow disruption). The impact is lower than account-changing operations
but should be fixed.

**Remediation:** Require the double-submit/session CSRF token for logout,
ideally with same-Site cookie policy plus origin/Fetch-Metadata checks.

### RS-RT-04 — Password-reset expiry and reuse are not enforced

**Severity:** High  
**Status:** Source-confirmed

Reset records are issued with `2099-01-01T00:00:00Z`, confirmation selects only
`used = 0`, and does not compare `expires_at` to the current time. The reset
record/token delivery workflow is not integrated with a mailer. The reset code
is inserted for existing users but is never presented or sent.

**Impact:** Intended reset-time controls are absent; in a mail-integrated
implementation, weak expiry or race handling could enable reuse/account
takeover.

**Remediation:** Short bounded expiry, constant-time token lookup, one-time
transactional consume, invalidate all sessions on reset, and a real SMTP/
provider transport. Remove/reset codes after use and add reset audit events.

### RS-RT-05 — Production cookie attributes are incomplete

**Severity:** Medium  
**Status:** Reproduced

Session and CSRF cookies lack `Secure`; no `HSTS` is emitted. The session cookie
is HttpOnly and SameSite=Strict, but the CSRF cookie is intentionally readable.

**Impact:** Session/csrf transport exposure if deployed over HTTP or behind
an incomplete TLS proxy.

**Remediation:** Set Secure in HTTPS environments, HSTS only after confirmed
HTTPS for the hostname, and keep HttpOnly for session. Consider `__Host-`
cookie prefixes and explicit Domain/Path policies.

### RS-RT-06 — Login/register CSRF and origin policy

**Severity:** Medium  
**Status:** Source-confirmed

Login and registration do not require CSRF proof. Login CSRF is often lower
impact and app-specific, but registration/login flows benefit from origin
checks and, for login, login-CSRF mitigation.

**Impact:** Login CSRF/session confusion or unwanted account creation under
attacker influence, depending on deployment and browser behavior.

**Remediation:** Validate Origin/Referer and Fetch Metadata for unsafe methods;
use login-CSRF or a pre-login token where supported. Decide registration policy
explicitly and test cross-origin posting.

### RS-RT-07 — Internal database errors can reach clients

**Severity:** Medium  
**Status:** Source-confirmed

The index handler returns database error text directly:
`(INTERNAL_SERVER_ERROR, error.to_string())`. Other handlers return generic
status codes, but some rendering/DB operations can leak details in logs or
responses.

**Impact:** Schema, backend, and internal implementation disclosure.

**Remediation:** Generic user-facing 500s, structured server logs with request
ID, redaction, and separate public/internal error types.

### RS-RT-08 — CSP is inconsistent with rendered inline styles

**Severity:** Low/Medium  
**Status:** Browser-reproduced

The browser console reported inline style blocked by
`default-src 'self'` because the CSP has no style-src and uses no nonce/hash.

**Impact:** Template styling/functionality breaks; an overly broad CSP
relaxation may create XSS risk.

**Remediation:** Move styling to a same-origin stylesheet and set
`style-src 'self'` (or use carefully managed hashes/nonces). Remove inline
style attributes and test browser console cleanly.

### RS-RT-09 — SQLite native dependency advisory

**Severity:** Medium/High depending deployment exposure  
**Status:** Reproduced by dependency audit

`libsqlite3-sys 0.30.1` is flagged RUSTSEC-2026-0459; solution >=0.39.0.
The workspace was upgraded from SQLx 0.8/Askama 0.14 to SQLx 0.9.1/Askama
0.16.1, but released 0.9.1 still resolves `libsqlite3-sys 0.30.1`, and
Askama 0.16.1 still resolves `basic-toml 0.1.10`. The configured registry
did not provide a compatible patched SQLx graph at assessment time.

**Impact:** Native SQLite vulnerability exposure where reachable, and an
unreliable/supply-chain warning state.

**Remediation:** Upgrade SQLx/libsqlite3-sys-compatible versions and rerun
audit/tests. Replace or document unmaintained `basic-toml`; regenerate lockfile
from a clean, immutable install and treat yanked crates as blocking unless
explicitly justified.

### RS-RT-10 — CLI destructive copy semantics require adversarial review

**Severity:** Medium  
**Status:** Implemented and smoke-tested; review is source-confirmed

`new --force` removes the resolved destination. The destination is nested
under the source in this workflow, and source/destination identity/races must
be proven safe across symlinks and unusual names. Copying user-controlled
tree content should not follow symlinks or overwrite outside allowlisted roots.

**Impact:** Accidental recursive deletion or data loss, especially if
destination resolves inside source or a symlink.

**Remediation:** Canonicalize and verify source/destination relationship,
reject destination == source or destination containing source, reject symlink
entries, require `--force` confirmation on TTY, and add a scope/rollback
preview. Test with symlinks, same/different filesystem, and destination
collision.

## Lower-confidence / needs dedicated tests

- Login and reset account enumeration through timing/status differences.
- Session fixation and concurrent-session behavior.
- Password-reset races and token reuse.
- SQL injection/XSS: source uses parameterized queries and Askama escaping,
  but runtime focused tests should prove rendered output and route behavior.
- Ownership bypass for malformed IDs or NULL legacy `user_id`.
- CLI package-name, Unicode, and path edge cases.
- Scaffold copying symlinks, FIFOs, large files, and permissions.
- HTTP methods and malformed form content.
- Request-size limits and slowloris/large-body availability.

## Positive findings

- SQLx is used for database values in reviewed application paths.
- No `unsafe {}` or direct SQL concatenation was found in reviewed application
  code.
- Argon2 password hashing is used.
- Session cookie is HttpOnly and SameSite=Strict.
- X-Content-Type-Options, frame denial, CSP, request IDs, and timeouts are
  present.
- Request parameters are length-bounded for posts and passwords.
- Ownership checks are present on post update/delete.
- Local CLI scaffold creation completed and Cargo metadata resolved.

## Recommended remediation priority

### P0 — before any production or public beta
1. Upgrade/replace vulnerable SQLite dependency and regenerate lockfile.
2. Implement real session expiry and secure reset lifecycle.
3. Add auth/reset rate limiting and abuse monitoring.
4. Fix CSRF on logout and unsafe-method origin policy.
5. Remove error-detail leakage.

### P1 — before release
1. Secure cookies and HSTS policy.
2. Fix CSP/UI styling.
3. CLI destination/symlink hardening and tests.
4. Security audit events and redaction.
5. HTTP integration and focused abuse-case test suite.

### P2 — hardening
1. HMAC/signed or opaque state model for sessions.
2. Database upgrades/migrations and multi-instance job semantics.
3. External SMTP/storage providers and secret management.
4. Independent security review and benchmark evidence.

## Production release gate

Do not mark 1.0 production release until all P0/P1 findings are resolved or
formally risk-accepted, native and application dependency audits are clean,
tests cover the abuse cases above, deployment TLS/cookies are verified, and an
independent security review is complete.


# Rust Snail Developer Guide

## Architecture

```text
Developer application
  -> Rust Snail framework API
  -> HTTP/middleware (Axum + Tower)
  -> database/auth/policy/storage adapters
  -> Tokio runtime
```

The framework core is modular and applications should remain editable rather
than generated behind opaque abstractions. New integrations should have narrow
traits/adapters and explicit configuration.

## Workspace layout

- `crates/rust-snail`: reusable framework modules.
- `crates/rust-snail-cli`: Clap application and scaffold code.
- `examples/blog`: vertical reference application.
- `assets/branding`: icon/logo package.
- `tasks`: plans and assessment reports.

## Conventions

- Parameterize SQLx queries; never concatenate untrusted values.
- Validate external input at boundaries and enforce lengths/formats.
- Perform authorization on the specific resource, not only authentication.
- Keep secrets in environment/secret-manager configuration, never source.
- Render errors publicly as generic statuses; log details with request IDs.
- Keep state-changing browser actions CSRF/origin protected.
- Keep session/reset lifetimes bounded and test them with fake clocks or UTC
  database timestamps.
- Add tests beside behavior and run focused tests before the full suite.

## Adding a route

1. Add a route with explicit method and state.
2. Add boundary types and validation.
3. Add authentication/authorization checks.
4. Add CSRF/origin handling for unsafe browser methods.
5. Add public/internal error handling.
6. Add tracing fields and tests.
7. Update routes/help/OpenAPI where applicable.

## Database migrations

This reference currently bootstraps SQLite with `CREATE TABLE IF NOT EXISTS`
and one additive column. It is not an upgrade-system guarantee. Production
migrations should be versioned, forward/rollback tested, and checked for data
preservation.

## CLI development

The CLI uses Clap's derive API. Keep command behavior predictable:

- subcommands are grouped and discoverable
- each command has examples/help
- output is quiet and readable when redirected
- destructive actions have `--force`/confirmation
- dry-run is side-effect free
- destination/symlink boundaries are canonicalized and verified

## Security workflow

Use threat modeling and abuse cases for auth, user input, storage, and external
integrations. Minimum release checks:

- dependency/native audit
- auth/reset limiter tests
- session expiry tests
- CSRF/origin tests
- cookie/TLS/HSTS verification
- error/redaction review
- CLI destination/symlink tests
- independent security review

## Documentation maintenance

Update README and this guide whenever public CLI/API/config behavior changes.
Architecture decisions should use short ADRs under `docs/adr/` when durable
context would otherwise be lost.

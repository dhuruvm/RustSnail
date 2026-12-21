<div align="center">
  <img src="assets/branding/rust-snail-icon-256.png" width="160" alt="Rust Snail icon">
  <h1>Rust Snail</h1>
  <p><strong>Friendly, batteries-included Rust web application tooling.</strong></p>
</div>

Rust Snail combines Axum/Tokio, SQLx, Askama, structured tracing, secure
application defaults, a practical CLI, and a maintained example application.
This repository is a release-candidate foundation; independently audited
1.0 production certification is not implied until the remaining release gates
documented below are complete.

## Choose a guide

- **Application users:** [Quick start](#quick-start)
- **End-user guide:** [User guide](docs/user-guide.md)
- **CLI users:** [Rust Snail CLI](#rust-snail-cli)
- **Framework developers:** [Developer guide](docs/developer-guide.md)
- **Security reviewers:** [Red-team plan](tasks/redteam-plan.md) and
  [final report](tasks/redteam-final-report.md)
- **Release maintainers:** [Finalization plan](tasks/finalization-plan.md)

## Quick start

Requirements:

- Rust stable
- Cargo
- SQLite (bundled through SQLx in this workspace)

```powershell
Copy-Item .env.example .env
cargo run -p rust-snail-blog
```

Open `http://localhost:8080/`. Health is available at `/health`.

## Rust Snail CLI

Build and run the CLI:

```powershell
cargo run -p rust-snail-cli -- --help
```

Commands:

| Command | Purpose |
|---|---|
| `rust-snail new <name>` | Create a project from the maintained workspace/example |
| `rust-snail new <name> --dry-run` | Preview scaffold creation without writing files |
| `rust-snail new <name> --force` | Replace an existing destination |
| `rust-snail dev` | Start `rust-snail-blog` |
| `rust-snail migrate` | Explain/apply the application's startup migration path |
| `rust-snail routes` | Print known example routes |
| `rust-snail doctor` | Check toolchain, workspace, and effective configuration |

Use `rust-snail <command> --help` for command-specific help. Set `NO_COLOR=1`
to disable terminal styling.

## Workspace

```text
crates/rust-snail/       reusable framework core
crates/rust-snail-cli/   Rust Snail command-line application
examples/blog/           maintained full-stack reference application
assets/branding/         Rust Snail logo/icon package
docs/                    user/developer documentation
tasks/                   plans and assessment reports
```

## Included Foundation 1/Foundation 2 capabilities

- Axum/Tokio HTTP routing and middleware
- SQLx SQLite connection, migrations, health checks
- Askama server rendering and external CSS
- Argon2 password hashing
- Session and CSRF checks for protected mutations
- Password-reset records and bounded expiry
- Registration, login, logout, and post ownership policies
- Structured JSON-capable tracing and request IDs
- Graceful shutdown and bounded request timeout
- CLI project scaffolding, doctor diagnostics, and routes

Upload/email/job/admin/OpenAPI items may exist only as explicit framework seams
or reference examples. Do not describe provider integrations as complete unless
credentials, delivery, retry, observability, and tests are included.

## Configuration

| Variable | Default | Purpose |
|---|---|---|
| `HOST` | `0.0.0.0` | Bind address |
| `PORT` | `8080` | HTTP port |
| `DATABASE_URL` | `sqlite:rust_snail.db` | SQLx SQLite URL |
| `RUST_SNAIL_ENV` | `development` | Environment mode |
| `RUST_LOG` | `info` | tracing filter |

Production HTTPS requires external TLS/reverse-proxy termination and
`RUST_SNAIL_ENV=production`. Secure cookies and HSTS are applied for production;
verify both behind the actual proxy/hostname before release.

## Quality and verification

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo audit
```

`cargo audit` is a known-advisory check, not a complete supply-chain or security
review. Review lockfile changes and dependency provenance separately.

## Container

```powershell
docker compose up --build
```

The container should be placed behind TLS. Persist `/data` for SQLite.
SQLite is appropriate for bounded/small deployments and should not be assumed
to satisfy every multi-instance or PostgreSQL migration requirement.

## Release status

This release candidate is **not** certified for production merely because it
builds and has smoke tests. Remaining gates include:

- resolved or formally accepted dependency findings
- complete HTTP/abuse-case test coverage
- independent security review
- migration upgrade/rollback tests
- multi-instance limiter/job behavior
- repeatable benchmark evidence
- TLS/cookie/HSTS verification
- real provider integrations where advertised

## Trademark/brand assets

The extracted icon assets are derived from the supplied Rust Snail dark-mode
logo. Review licensing/trademark policy before commercial redistribution.


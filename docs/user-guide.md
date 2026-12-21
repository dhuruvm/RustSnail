# Rust Snail User Guide

## Start the reference application

```powershell
Copy-Item .env.example .env
cargo run -p rust-snail-blog
```

Open `http://localhost:8080/`.

## Application routes

- `/`: application index/post list
- `/register`: create an account
- `/login`: create a session
- `/logout`: end a session
- `/password-reset`: request a reset
- `/password-reset/confirm`: consume a reset
- `/health`: database/uptime health

## CLI

```powershell
cargo run -p rust-snail-cli -- --help
cargo run -p rust-snail-cli -- doctor
cargo run -p rust-snail-cli -- routes
cargo run -p rust-snail-cli -- new my-app --dry-run
```

Scaffolds are created in the current directory. Review and test every generated
project before running in production.

## Troubleshooting

### Port already in use

Set `PORT` to an available port:

```powershell
$env:PORT="8081"
cargo run -p rust-snail-blog
```

### Database cannot open

Check `DATABASE_URL`, directory permissions, and whether SQLite database
artifacts are on persistent storage. Remove only disposable test databases.

### Browser console CSP/style errors

Use the maintained external stylesheet at
`examples/blog/static/app.css`; do not add broad CSP relaxation without
reviewing XSS impact.

### Dependency audit warnings

Run `cargo audit` and review the advisory and `Cargo.lock`. An audit is not
proof that a dependency is safe; assess reachability and supply chain.

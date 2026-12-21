# Rust Snail CLI Redesign Plan

## Sources reviewed
- Clap derive tutorial and application settings:
  https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html
- GitHub CLI manual:
  https://cli.github.com/manual/
- Rust Clippy documentation:
  https://clippy.rust-lang.org/

## Findings
- Good CLIs lead with a concise command identity, grouped commands, predictable usage,
  and examples.
- Help should be scannable; rich one-line descriptions are better than walls of text.
- Actions should report a clear start, result, and next step.
- Diagnostics should separate checks, failures, and remediation.
- Destructive or expensive actions need explicit confirmation or a dry-run/force policy.
- ANSI styling must be useful without becoming unreadable or breaking redirected output.

## Target experience

```text
Rust Snail 0.1.0
Opinionated, batteries-included Rust web applications

Usage: rust-snail <COMMAND>

Commands:
  new       Create a new Rust Snail application
  dev       Start the development server
  migrate   Run database migrations
  routes    Print application routes
  doctor    Check local prerequisites and configuration
  help      Print this message or help for a subcommand

Quick start:
  rust-snail new my-app
  cd my-app
  rust-snail dev
```

## Implementation slices
1. Replace the minimal Clap definition with branded metadata, command aliases,
   examples, and subcommand-oriented help.
2. Add consistent terminal status primitives: branded header, success, warning,
   error, and “next step” output. Disable styling when output is redirected.
3. Implement `new` as a real scaffold operation based on the maintained example,
   with collision protection and `--force`/`--dry-run` choices.
4. Improve `doctor` into structured prerequisites/configuration checks with
   remediation.
5. Improve `routes` and `migrate` output and validate that commands run from a Rust
   Snail workspace.
6. Format, test, compile, and run help/subcommand smoke checks.

## Acceptance criteria
- `rust-snail --help` is concise and visually recognizable.
- Every command has useful `--help`.
- `rust-snail new <name>` creates a runnable project when run from the source
  workspace.
- Existing destinations are not overwritten without explicit `--force`.
- `doctor` reports executable checks and the effective configuration.
- Plain/non-TTY output contains no unnecessary ANSI styling.
- The CLI builds and focused smoke checks pass.

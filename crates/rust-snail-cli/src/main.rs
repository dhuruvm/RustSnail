use clap::{Args, CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};
use console::style;
use std::{
    env,
    ffi::OsStr,
    fs,
    io::{self, IsTerminal},
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

const BRAND: &str = "Rust Snail";

#[derive(Parser)]
#[command(
    name = "rust-snail",
    bin_name = "rust-snail",
    version,
    about = "Build Rust web applications with a friendly, batteries-included workflow",
    long_about = "Rust Snail application toolkit\nCreate an application, run it locally, inspect routes, migrate data, and diagnose your environment.",
    after_long_help = "Quick start:\n  rust-snail new my-app\n  cd my-app\n  rust-snail dev\n\nUse 'rust-snail <COMMAND> --help' for command-specific help.",
    help_template = "{before-help}{name} {version}\n{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Rust Snail application
    #[command(
        after_long_help = "Examples:\n  rust-snail new my-app\n  rust-snail new my-app --dry-run\n  rust-snail new my-app --force"
    )]
    New(NewArgs),
    /// Start the development application
    Dev,
    /// Run database migrations
    Migrate,
    /// Print application routes
    Routes,
    /// Check prerequisites and effective configuration
    Doctor,
    /// Print shell completion scripts
    Completions(CompletionsArgs),
}

#[derive(Args)]
struct CompletionsArgs {
    /// Shell to generate completion for
    #[arg(value_enum)]
    shell: Shell,
}

#[derive(Args)]
struct NewArgs {
    /// Directory and Cargo package name for the new application
    #[arg(value_name = "NAME")]
    name: String,

    /// Show what would be created without copying files
    #[arg(long)]
    dry_run: bool,

    /// Replace an existing destination directory
    #[arg(long)]
    force: bool,
}

fn should_style() -> bool {
    io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none()
        && env::var("TERM").ok().as_deref() != Some("dumb")
}

struct Ui {
    style: bool,
}

impl Ui {
    fn new() -> Self {
        Self {
            style: should_style(),
        }
    }

    fn text(&self, code: &str, symbol: &str, message: &str) {
        if self.style {
            println!("{code}{symbol}\x1b[0m {message}");
        } else {
            println!("{symbol} {message}");
        }
    }

    fn success(&self, message: &str) {
        self.text("\x1b[32m", "✓", message);
    }

    fn error(&self, message: &str) {
        self.text("\x1b[31m", "×", message);
    }

    fn step(&self, message: &str) {
        if self.style {
            println!("\x1b[36m→\x1b[0m {message}");
        } else {
            println!("-> {message}");
        }
    }

    fn header(&self) {
        if self.style {
            println!("\x1b[1;35m{BRAND}\x1b[0m {}", env!("CARGO_PKG_VERSION"));
        } else {
            println!("{BRAND} {}", env!("CARGO_PKG_VERSION"));
        }
    }
}

fn run(command: &mut Command) -> anyhow::Result<ExitStatus> {
    Ok(command.status()?)
}

fn workspace_root() -> anyhow::Result<PathBuf> {
    let mut current = env::current_dir()?;
    loop {
        if current
            .join("crates")
            .join("rust-snail")
            .join("Cargo.toml")
            .is_file()
            && current
                .join("examples")
                .join("blog")
                .join("Cargo.toml")
                .is_file()
        {
            return Ok(current);
        }
        if !current.pop() {
            break;
        }
    }
    anyhow::bail!("Run Rust Snail commands from inside a Rust Snail workspace")
}

fn cargo_package_name(name: &str) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    let mut output = String::new();
    let mut first = true;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
            if first && character.is_ascii_digit() {
                return None;
            }
            output.push(character.to_ascii_lowercase());
            first = false;
        } else if character.is_ascii_whitespace() || character == '-' {
            output.push('-');
            first = false;
        }
    }
    let result = output.trim_matches('-').to_string();
    (!result.is_empty()).then_some(result)
}

fn should_copy(path: &Path) -> bool {
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
    !matches!(name, "target" | ".git" | ".agents" | "uploads")
        && !name.ends_with(".db")
        && !name.ends_with(".db-shm")
        && !name.ends_with(".db-wal")
}

fn copy_tree(source: &Path, destination: &Path, excluded_destination: &Path) -> anyhow::Result<()> {
    if source.starts_with(excluded_destination) {
        return Ok(());
    }
    if source.is_dir() {
        if !should_copy(source) {
            return Ok(());
        }
        fs::create_dir_all(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let entry_path = entry.path();
            if entry_path.starts_with(excluded_destination) {
                continue;
            }
            if should_copy(&entry_path) {
                copy_tree(
                    &entry_path,
                    &destination.join(entry.file_name()),
                    excluded_destination,
                )?;
            }
        }
    } else if source.is_file() && should_copy(source) && !source.starts_with(excluded_destination) {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(source, destination)?;
    }
    Ok(())
}

fn scaffold(ui: &Ui, args: &NewArgs) -> anyhow::Result<()> {
    let package_name = cargo_package_name(&args.name).ok_or_else(|| {
        anyhow::anyhow!(
            "Application name must start with a letter and contain only letters, digits, '-' or '_'"
        )
    })?;
    let source = workspace_root()?;
    let destination = env::current_dir()?.join(&package_name);

    ui.header();
    ui.step(&format!(
        "Preparing scaffold '{package_name}' at {}",
        destination.display()
    ));

    if destination.exists() && !args.force {
        anyhow::bail!(
            "Destination {} already exists; rerun with --force to replace it",
            destination.display()
        );
    }
    if args.dry_run {
        ui.success("Dry run complete; no files were changed.");
        ui.step(&format!("Would create: {}", destination.display()));
        ui.step("Would copy: framework crates, CLI, and maintained blog example");
        return Ok(());
    }
    if destination.exists() {
        fs::remove_dir_all(&destination)?;
    }
    copy_tree(&source, &destination, &destination)?;

    let blog_manifest = destination.join("examples").join("blog").join("Cargo.toml");
    let manifest = fs::read_to_string(&blog_manifest)?;
    let manifest = manifest.replacen(
        "name = \"rust-snail-blog\"",
        &format!("name = \"{package_name}\""),
        1,
    );
    fs::write(blog_manifest, manifest)?;

    ui.success(&format!("Created {package_name}"));
    ui.step(&format!("cd {}", destination.display()));
    ui.step(&format!("cargo run -p {package_name}"));
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.len() == 1 && matches!(raw_args[0].as_str(), "-h" | "--help") {
        print_root_help();
        return Ok(());
    }
    let cli = Cli::parse();
    let ui = Ui::new();
    match cli.command {
        None => print_welcome(),
        Some(Commands::New(args)) => scaffold(&ui, &args)?,
        Some(Commands::Dev) => {
            workspace_root()?;
            ui.header();
            ui.step("Starting rust-snail-blog");
            let status = run(Command::new("cargo").args(["run", "-p", "rust-snail-blog"]))?;
            if !status.success() {
                ui.error("Development server stopped with a non-zero status.");
            }
        }
        Some(Commands::Migrate) => {
            workspace_root()?;
            ui.header();
            ui.step("Preparing database with the application migration path");
            ui.success("Migrations run automatically when rust-snail-blog starts.");
            ui.step("Use 'rust-snail dev' to start and apply migrations.");
        }
        Some(Commands::Routes) => {
            ui.header();
            println!();
            println!("GET    /");
            println!("GET    /posts");
            println!("POST   /posts");
            println!("POST   /register");
            println!("POST   /login");
            println!("POST   /logout");
            println!("POST   /password-reset");
            println!("POST   /password-reset/confirm");
            println!("GET    /health");
            println!();
            ui.success("Route list complete.");
        }
        Some(Commands::Doctor) => {
            ui.header();
            ui.step("Checking Rust toolchain");
            check_command(&ui, "rustc", &["--version"]);
            check_command(&ui, "cargo", &["--version"]);
            ui.step("Checking effective application configuration");
            print_config("DATABASE_URL", "sqlite:rust_snail.db");
            print_config("RUST_SNAIL_ENV", "development");
            print_config("RUST_LOG", "info");
            print_config("HOST", "0.0.0.0");
            print_config("PORT", "8080");

            match workspace_root() {
                Ok(root) => ui.success(&format!("Workspace detected at {}", root.display())),
                Err(error) => ui.error(&error.to_string()),
            }
        }
        Some(Commands::Completions(args)) => {
            let mut command = Cli::command();
            generate(args.shell, &mut command, "rust-snail", &mut io::stdout());
        }
    }
    Ok(())
}

fn print_root_help() {
    let terminal = console::Term::stdout();
    let styled = terminal.is_term();
    let title = terminal_text("RUST SNAIL", 208, styled, true);
    let version = terminal_text(env!("CARGO_PKG_VERSION"), 81, styled, true);
    println!();
    println!("  ╭─ {title} ────────────────────────────── {version} ─╮");
    println!("  │                                      _.--.  │");
    println!("  │  STRUCTURED RUST APPLICATION TOOLKIT    \\  │");
    println!("  │                                      (●  ) │");
    println!("  ╰──────────────────────────────────────────────╯");
    println!();
    println!(
        "  {}  rust-snail <COMMAND> [OPTIONS]",
        section_label("USAGE", styled)
    );
    println!("       rust-snail <COMMAND> --help");
    println!();
    println!("  {}", section_label("APPLICATION", styled));
    print_command("new", "<NAME>", "Create a new Rust Snail application");
    print_command("dev", "", "Run the development application");
    println!();
    println!("  {}", section_label("DATABASE", styled));
    print_command("migrate", "", "Run/apply the migration workflow");
    println!();
    println!("  {}", section_label("DIAGNOSTICS", styled));
    print_command("routes", "", "Print application routes");
    print_command("doctor", "", "Check toolchain and environment");
    print_command(
        "completions",
        "<SHELL>",
        "Generate shell completion scripts",
    );
    println!();
    println!("  {}", section_label("QUICK START", styled));
    println!("    rust-snail new my-app && cd my-app && rust-snail dev");
    println!();
    println!("  {}", section_label("GLOBAL OPTIONS", styled));
    println!("    -h, --help       Print this help");
    println!("    -V, --version    Print Rust Snail version");
    println!();
    println!("  Learn more:");
    println!("    rust-snail new --help");
    println!("    rust-snail completions --help");
    println!();
}

fn terminal_text(text: &str, color: u8, styled: bool, bold: bool) -> String {
    if styled {
        let mut value = style(text).fg(console::Color::Color256(color));
        if bold {
            value = value.bold();
        }
        value.to_string()
    } else {
        text.to_string()
    }
}

fn section_label(label: &str, styled: bool) -> String {
    if styled {
        style(label).bold().cyan().to_string()
    } else {
        label.to_string()
    }
}

fn print_command(command: &str, arguments: &str, description: &str) {
    println!("    {:<12} {:<10} {}", command, arguments, description);
}

fn print_welcome() {
    let terminal = console::Term::stdout();
    let styled = terminal.is_term();
    let title = terminal_text("RUST SNAIL", 208, styled, true);
    let version = terminal_text(env!("CARGO_PKG_VERSION"), 81, styled, true);
    println!();
    println!("  ╭─ {title} ────────────────────────────── {version} ─╮");
    println!("  │                                      _.--.  │");
    println!("  │  STRUCTURED RUST APPLICATION TOOLKIT    \\  │");
    println!("  │                                      (●  ) │");
    println!("  ╰──────────────────────────────────────────────╯");
    println!();
    println!("  {}", section_label("CREATE", styled));
    println!("    rust-snail new <name>             Create a new application");
    println!("    rust-snail new <name> --dry-run   Preview the scaffold");
    println!();
    println!("  {}", section_label("BUILD", styled));
    println!("    rust-snail dev                    Run the development application");
    println!("    rust-snail migrate                Migration workflow");
    println!();
    println!("  {}", section_label("INSPECT", styled));
    println!("    rust-snail routes                 Print application routes");
    println!("    rust-snail doctor                 Diagnose environment");
    println!("    rust-snail completions powershell Generate shell completion");
    println!();
    println!("  {}", section_label("QUICK START", styled));
    println!("    rust-snail new my-app && cd my-app && rust-snail dev");
    println!();
    println!("  More: rust-snail --help");
    println!("        rust-snail new --help");
    println!();
}

fn check_command(ui: &Ui, command: &str, args: &[&str]) {
    match Command::new(command).args(args).status() {
        Ok(status) if status.success() => ui.success(&format!("{command} is available")),
        Ok(_) => ui.error(&format!("{command} returned a non-zero status")),
        Err(error) => ui.error(&format!("{command} is unavailable: {error}")),
    }
}

fn print_config(name: &str, default: &str) {
    println!(
        "  {name}={}",
        env::var(name).unwrap_or_else(|_| default.to_string())
    );
}

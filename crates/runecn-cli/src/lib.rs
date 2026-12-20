//! The `runecn` command. `docs/registry.md` describes the design.

mod add;
mod app;
pub mod build;
mod modules;
mod plan;
mod registry;
mod source;

use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "runecn", about, version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Set up this app: the theme, the font, and the `ui` module they go in.
    Init {
        #[command(flatten)]
        from: From,
        /// Show what would change, and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Copy components, and everything they need, into this app. Sets the app up first if needed.
    Add {
        #[arg(required = true)]
        components: Vec<String>,
        #[command(flatten)]
        from: From,
        /// Show what would change, and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// List the components there are, and which ones this app has.
    List {
        #[command(flatten)]
        from: From,
    },
    /// Write registry.json from the components' source. For work on runecn itself.
    Build,
}

/// Where to copy from.
#[derive(Args)]
struct From {
    /// Use a local folder or another git URL instead of runecn's GitHub repository. Only what is
    /// committed there counts.
    #[arg(long, value_name = "FOLDER|URL")]
    registry: Option<String>,
}

pub fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Init { from, dry_run } => add::init(&from, dry_run),
        Command::Add {
            components,
            from,
            dry_run,
        } => add::add(&components, &from, dry_run),
        Command::List { from } => add::list(&from),
        Command::Build => build::run(),
    }
}

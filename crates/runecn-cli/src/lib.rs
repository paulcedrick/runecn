//! The `runecn` command. `docs/registry.md` describes the design.

mod add;
mod app;
pub mod build;
mod merge;
mod modules;
mod plan;
mod registry;
mod source;

use std::convert::Infallible;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "runecn", about, version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Set up this app: the theme, the font, and the `ui` module they go in.
    Init(Options),
    /// Copy components, and everything they need, into this app. Sets the app up first if needed.
    Add {
        #[arg(required = true, value_parser = item_name)]
        components: Vec<String>,
        /// Take our version of the components you name, and lose your changes to them.
        #[arg(long)]
        overwrite: bool,
        #[command(flatten)]
        options: Options,
    },
    /// Bring components up to date and keep your changes. All of them, if you name none.
    Update {
        #[arg(value_parser = item_name)]
        components: Vec<String>,
        /// Take our version of the components you name, and lose your changes to them.
        #[arg(long, requires = "components")]
        overwrite: bool,
        #[command(flatten)]
        options: Options,
    },
    /// Show what `update` would change.
    Diff {
        #[arg(value_parser = item_name)]
        components: Vec<String>,
        #[command(flatten)]
        from: From,
    },
    /// List the components there are, and which ones this app has.
    List {
        #[command(flatten)]
        from: From,
    },
    /// Write registry.json from the components' source. For work on runecn itself.
    Build,
}

#[derive(Args)]
struct Options {
    #[command(flatten)]
    from: From,
    /// Show which files would change, and change nothing.
    #[arg(long)]
    dry_run: bool,
}

/// Where to copy from.
#[derive(Args)]
struct From {
    /// Use a local folder or another git URL instead of runecn's GitHub repository. Only what is
    /// committed there counts.
    #[arg(long, value_name = "FOLDER|URL")]
    registry: Option<String>,
    /// Use the components as they were at this runecn commit, instead of the newest.
    #[arg(long, value_name = "COMMIT")]
    at: Option<String>,
}

/// `aspect_ratio`, as the file is called, works as well as `aspect-ratio`.
fn item_name(text: &str) -> Result<String, Infallible> {
    Ok(text.replace('_', "-"))
}

/// `command` is how the user runs it, for the help: `rune cn` is a second way.
pub fn main(command: &'static str) -> ExitCode {
    let matches = Cli::command().bin_name(command).get_matches();
    let result = Cli::from_arg_matches(&matches)
        .map_err(Into::into)
        .and_then(run);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Init(options) => add::init(&options),
        Command::Add {
            components,
            overwrite,
            options,
        } => add::add(&components, overwrite, &options),
        Command::Update {
            components,
            overwrite,
            options,
        } => add::update(&components, overwrite, &options),
        Command::Diff { components, from } => add::diff(&components, &from),
        Command::List { from } => add::list(&from),
        Command::Build => build::run(),
    }
}

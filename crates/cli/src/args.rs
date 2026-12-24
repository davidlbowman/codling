//! What people can type.

use clap::{Args, Parser, Subcommand};
use codling_core::DebtKind;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
    /// The repo, or a directory in it
    #[arg(default_value = ".", global = true)]
    pub path: PathBuf,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Start here: write down the standards that fit this codebase
    Onboard {
        /// Only show what would be added
        #[arg(long)]
        dry_run: bool,
    },
    /// Hatch the codling, and write the settings your team shares
    Init {
        /// What to call it. It picks a name itself if left out
        #[arg(long)]
        name: Option<String>,
        /// How many commits back its story starts
        #[arg(long, default_value_t = 30)]
        back: usize,
    },
    /// Keep your codling on screen while you work
    Watch,
    /// Show how strong each package is
    Team {
        /// How many packages to list
        #[arg(long, default_value_t = 20)]
        top: usize,
    },
    /// Print a picture of your codling as SVG, for a README
    Badge,
    /// Measure every function in a repo
    Scan {
        /// Print full results as JSON
        #[arg(long)]
        json: bool,
        /// How many of the most complex functions to list
        #[arg(long, default_value_t = 10)]
        top: usize,
    },
    /// Show all debt, by kind
    Debt {
        /// Print every finding as JSON
        #[arg(long)]
        json: bool,
        /// How many of each kind to list
        #[arg(long, default_value_t = 5)]
        top: usize,
    },
    /// Show the debt worth fixing next, as a work order
    Next(NextArgs),
    /// Send your coding agent to fix the worst debt, and check what it did
    Fix(FixArgs),
    /// Send your coding agent to settle on one way to do something, everywhere
    Steer(SteerArgs),
    /// Show what your changes did to the debt
    Check(CheckArgs),
    /// Show, add, change and remove what this codebase does one way
    Standard(StandardArgs),
    /// Add a skill that helps your agent find and choose this codebase's standard
    Skill,
    /// Show how your codling feels about the last commit
    React,
    /// Show your codling after each commit you make in this repo
    Hook,
    /// Let agents ask for work over the Model Context Protocol
    Mcp,
}

#[derive(Args)]
pub(crate) struct NextArgs {
    #[command(flatten)]
    pub query: NextQuery,
    /// Print work orders as JSON, for agents
    #[arg(long)]
    pub json: bool,
}

/// Which work orders to look for.
#[derive(Args)]
pub(crate) struct NextQuery {
    /// Only this kind of debt: tangled, copied, circular or unused
    #[arg(long)]
    pub kind: Option<DebtKind>,
    /// Test results as LCOV or a Go cover profile
    #[arg(long)]
    pub coverage: Option<PathBuf>,
    /// How many work orders to show
    #[arg(long, default_value_t = 1)]
    pub count: usize,
}

#[derive(Args)]
pub(crate) struct FixArgs {
    /// Only this kind of debt: tangled, copied, circular or unused
    #[arg(long)]
    pub kind: Option<DebtKind>,
    /// A command that reads its task from standard input, such as "codex exec".
    /// Claude Code if left out
    #[arg(long, env = "CODLING_AGENT")]
    pub agent: Option<String>,
    /// Print what the agent would be asked, without starting it
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub(crate) struct SteerArgs {
    /// Only this job, such as "handling errors". The agent chooses if left out
    #[arg(long)]
    pub job: Option<String>,
    /// Only write down what is mixed, so you can choose
    #[arg(long)]
    pub plan: bool,
    /// A command the agent may run without asking, such as "cargo clippy".
    /// Can be repeated
    #[arg(long)]
    pub allow: Vec<String>,
    /// A command that reads its task from standard input, such as "codex exec".
    /// Claude Code if left out
    #[arg(long, env = "CODLING_AGENT")]
    pub agent: Option<String>,
    /// Print what the agent would be asked, without starting it
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub(crate) struct CheckArgs {
    /// Commit to compare with [default: where your branch left the main one]
    #[arg(long)]
    pub base: Option<String>,
    /// Print the comparison as JSON
    #[arg(long)]
    pub json: bool,
    /// Print a summary for a pull request
    #[arg(long, conflicts_with = "json")]
    pub markdown: bool,
    /// Exit with 1 if any debt got worse or more rules are broken. Off by default
    #[arg(long)]
    pub strict: bool,
}

#[derive(Args)]
pub(crate) struct StandardArgs {
    #[command(subcommand)]
    pub action: Option<StandardAction>,
    /// Print every place as JSON
    #[arg(long)]
    pub json: bool,
    /// How many places to list for each standard
    #[arg(long, default_value_t = 5)]
    pub top: usize,
}

#[derive(Subcommand)]
pub(crate) enum StandardAction {
    /// Copy a standard into this repo
    Add {
        /// A file, another repo, or a name such as rust or rust-clock
        source: String,
        /// The file or directory that may do the job, for a standard that says
        /// where it belongs. Can be repeated. Found by itself if there already is one
        #[arg(long)]
        home: Vec<String>,
    },
    /// Choose a way, or change your mind
    Use {
        /// The standard, such as http-client
        name: String,
        /// One of its ways
        way: String,
    },
    /// Move old code to the chosen way without an agent, as far as its
    /// `swap` or `rewrite` can
    Move {
        /// The standard, such as http-client
        name: String,
        /// Only show what would move
        #[arg(long)]
        dry_run: bool,
    },
    /// Drop a standard
    Remove {
        /// The standard, such as http-client
        name: String,
    },
    /// Tell agents about the standards, after changing them by hand
    Sync,
}

//! What people can type.

use clap::{Args, Parser, Subcommand};
use codling_core::DebtKind;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
    /// The repo, or a directory in it
    #[arg(default_value = ".", global = true)]
    pub path: PathBuf,
}

#[derive(Subcommand)]
pub enum Command {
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
    /// Show what your changes did to the debt
    Check(CheckArgs),
    /// Let agents ask for work over the Model Context Protocol
    Mcp,
}

#[derive(Args)]
pub struct NextArgs {
    #[command(flatten)]
    pub query: NextQuery,
    /// Print work orders as JSON, for agents
    #[arg(long)]
    pub json: bool,
}

/// Which work orders to look for.
#[derive(Args)]
pub struct NextQuery {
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
pub struct CheckArgs {
    /// Commit to compare with [default: where your branch left the main one]
    #[arg(long)]
    pub base: Option<String>,
    /// Print the comparison as JSON
    #[arg(long)]
    pub json: bool,
    /// Print a summary for a pull request
    #[arg(long, conflicts_with = "json")]
    pub markdown: bool,
    /// Exit with 1 if any debt got worse. Off by default
    #[arg(long)]
    pub strict: bool,
}

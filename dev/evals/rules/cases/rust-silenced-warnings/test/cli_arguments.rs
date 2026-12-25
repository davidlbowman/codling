// needs: clap
use clap::{Args, Parser};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, allow_external_subcommands = true)]
pub struct Cli {
    #[arg(long, allow_hyphen_values = true)]
    pub filter: Option<String>,

    #[command(flatten)]
    pub output: Output,
}

#[derive(Args)]
pub struct Output {
    /// Allow the target to be overwritten
    #[arg(long = "allow-overwrite")]
    pub allow: bool,

    #[arg(short, long, default_value = "out")]
    pub directory: PathBuf,
}

pub fn target(cli: &Cli) -> Option<&PathBuf> {
    let free = cli.output.allow || !cli.output.directory.exists();
    free.then_some(&cli.output.directory)
}

#[expect(clippy::struct_excessive_bools)]
#[derive(Args)]
pub struct Verbosity {
    #[arg(long)]
    pub quiet: bool,
    #[arg(long)]
    pub trace: bool,
    #[arg(long)]
    pub json: bool,
    #[arg(long)]
    pub color: bool,
}

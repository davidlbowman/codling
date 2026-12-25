// needs: clap
use clap::{Parser, ValueEnum};

/// Ships a build to one of the regions.
#[derive(Debug, Parser)]
#[command(name = "deploy")]
pub struct Deploy {
    /// Where the build goes
    #[arg(long, value_enum, default_value_t = Region::Europe)]
    pub region: Region,

    /// Access token of the deploy user
    #[arg(long, env = "DEPLOY_TOKEN", hide_env_values = true)] //~
    pub token: String,

    /// Name of the environment, such as staging
    #[arg(long, default_value = "staging")]
    pub environment: String,

    #[arg(long, env)] //~
    pub dry_run: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Region {
    Europe,
    America,
}

impl Deploy {
    pub fn target(&self) -> String {
        let region = match self.region {
            Region::Europe => "eu",
            Region::America => "us",
        };
        format!("{}.{region}.example.net", self.environment)
    }
}

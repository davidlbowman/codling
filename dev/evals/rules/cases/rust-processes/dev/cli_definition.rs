// needs: clap
use clap::{Arg, ArgMatches, Command};

pub fn cli() -> Command {
    Command::new("garden")
        .about("Waters the plants")
        .subcommand_required(true)
        .subcommand(Command::new("water").arg(Arg::new("liters").required(true)))
        .subcommand(Command::new("spawn").about("Starts a new plant").arg(Arg::new("name")))
}

pub enum Action {
    Water(f32),
    Plant(String),
}

pub fn action(matches: &ArgMatches) -> Result<Action, String> {
    match matches.subcommand() {
        Some(("water", water)) => {
            let liters = water.get_one::<String>("liters").ok_or("no amount")?;
            liters.parse().map(Action::Water).map_err(|_| format!("not a number: {liters}"))
        }
        Some(("spawn", spawn)) => {
            let name = spawn.get_one::<String>("name").cloned();
            Ok(Action::Plant(name.unwrap_or_else(|| "rose".to_owned())))
        }
        _ => Err("nothing to do".to_owned()),
    }
}

pub fn run(line: &[&str]) -> Result<Action, String> {
    let matches = cli().try_get_matches_from(line).map_err(|e| e.to_string())?;
    action(&matches)
}

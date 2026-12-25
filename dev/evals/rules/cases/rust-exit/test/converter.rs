// needs: clap
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};

#[derive(Parser)]
pub struct Convert {
    #[arg(long)]
    pub from: String,
    #[arg(long)]
    pub to: String,
    pub amount: f64,
}

pub fn read() -> Convert {
    let convert = Convert::parse(); //?
    if convert.from == convert.to {
        Convert::command() //~
            .error(ErrorKind::ArgumentConflict, "both currencies are the same")
            .exit();
    }
    convert
}

pub fn read_from(arguments: &[&str]) -> Convert {
    Convert::try_parse_from(arguments).unwrap_or_else(|e| e.exit()) //~
}

pub fn check(arguments: &[&str]) -> Result<Convert, clap::Error> {
    Convert::try_parse_from(arguments)
}

pub fn convert(request: &Convert, rate: f64) -> String {
    format!("{:.2} {} = {:.2} {}", request.amount, request.from, request.amount * rate, request.to)
}

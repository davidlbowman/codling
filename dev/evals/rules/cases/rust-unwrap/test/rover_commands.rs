use std::io::{BufRead, Lines};

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Drive(i32),
    Turn(i16),
}

pub fn read<R: BufRead>(input: Lines<R>) -> impl Iterator<Item = Command> {
    input.map(Result::unwrap).filter(|line| !line.is_empty()).map(|line| { //~
        let mut words = line.split(' ');
        let verb = words.next().expect("split gives at least one part, even for an empty line");
        let amount = words.next().map(str::parse::<i32>).unwrap().unwrap(); //~
        match verb {
            "drive" => Command::Drive(amount),
            "turn" => Command::Turn(amount.try_into().unwrap()), //~
            other => unreachable!("mission control has no command {other}"),
        }
    })
}

pub fn position(commands: impl IntoIterator<Item = Command>) -> (f64, f64) {
    let (mut x, mut y, mut heading) = (0.0, 0.0, 0.0f64);
    for command in commands {
        match command {
            Command::Turn(degrees) => heading += f64::from(degrees).to_radians(),
            Command::Drive(metres) => {
                x += heading.cos() * f64::from(metres);
                y += heading.sin() * f64::from(metres);
            }
        }
    }
    (x, y)
}

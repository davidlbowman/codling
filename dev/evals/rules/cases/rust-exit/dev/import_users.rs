macro_rules! bail_out {
    ($code:expr, $($message:tt)+) => {{
        eprintln!($($message)+);
        ::std::process::exit($code) //~
    }};
}

pub struct User {
    pub name: String,
    pub age: u8,
}

pub fn parse(number: usize, line: &str) -> User {
    let Some((name, age)) = line.split_once(',') else {
        bail_out!(65, "line {number} has no comma"); //?
    };
    match age.trim().parse() {
        Ok(age) => User { name: name.trim().to_owned(), age },
        Err(e) => bail_out!(65, "line {number}: {e}"), //?
    }
}

pub fn import(text: &str) -> Vec<User> {
    text.lines().enumerate().map(|(index, line)| parse(index + 1, line)).collect()
}

pub fn adults(users: &[User]) -> usize {
    users.iter().filter(|user| user.age >= 18).count()
}

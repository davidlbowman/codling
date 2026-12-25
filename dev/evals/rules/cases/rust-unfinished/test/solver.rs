pub trait Solve {
    fn solve(&self, input: &str) -> u64;
}

macro_rules! days {
    ($($day:ident => $body:expr),* $(,)?) => {
        $(pub struct $day;
        impl Solve for $day {
            fn solve(&self, input: &str) -> u64 {
                let run: fn(&str) -> u64 = $body;
                run(input)
            }
        })*
    };
}

days! {
    First => |input| input.lines().filter_map(|l| l.parse::<u64>().ok()).sum(),
    Second => |input| input.bytes().filter(|b| *b == b'#').count() as u64,
    Third => |_| unimplemented!(), //~
}

pub fn all() -> Vec<Box<dyn Solve>> {
    vec![Box::new(First), Box::new(Second), Box::new(Third)]
}

pub fn best(input: &str) -> Option<u64> {
    #[cfg(debug_assertions)]
    dbg!(input.len()); //~
    all().iter().take(2).map(|day| day.solve(input)).max()
}

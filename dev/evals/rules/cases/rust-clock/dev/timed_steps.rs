use std::time;

pub struct Step {
    pub name: &'static str,
    pub took: time::Duration,
}

macro_rules! step {
    ($log:expr, $name:literal, $body:expr) => {{
        let begin = ::std::time::Instant::now(); //~
        let value = $body;
        $log.push(Step { name: $name, took: begin.elapsed() }); //~
        value
    }};
}

pub fn import(rows: &[&str], log: &mut Vec<Step>) -> i64 {
    let numbers: Vec<i64> = step!(log, "parse", { //?
        rows.iter().filter_map(|row| row.trim().parse().ok()).collect()
    });
    step!(log, "sum", numbers.iter().sum()) //?
}

pub fn slowest(log: &[Step]) -> Option<&Step> {
    log.iter().max_by_key(|step| step.took)
}

pub fn stamp<T>(items: Vec<T>) -> Vec<(T, time::SystemTime)> {
    items
        .into_iter()
        .map(|item| (item, time::SystemTime::now())) //~
        .collect()
}

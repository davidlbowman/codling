use std::ops::ControlFlow;
use std::process::Child;

pub const DOCS: &str = r#"
Rules may call exit(1) to stop early:

    if (size > 100) { exit(1); }
"#;

#[derive(Debug)]
pub struct Stopped(pub i32);

fn statement(line: &str) -> ControlFlow<i32, usize> {
    match line.trim().strip_prefix("exit(").and_then(|rest| rest.strip_suffix(");")) {
        Some(code) => ControlFlow::Break(code.parse().unwrap_or(1)),
        None => ControlFlow::Continue(line.len()),
    }
}

pub fn run(script: &str) -> Result<usize, Stopped> {
    let done = script.lines().try_fold(0, |total, line| statement(line).map_continue(|n| total + n));
    match done {
        ControlFlow::Continue(total) => Ok(total),
        ControlFlow::Break(code) => Err(Stopped(code)),
    }
}

pub fn stop(mut helper: Child) -> std::io::Result<Option<i32>> {
    helper.kill()?;
    helper.wait().map(|status| status.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_with_the_code() {
        let Err(Stopped(code)) = run("a = 1\nexit(4);\nb = 2") else {
            std::process::exit(1);
        };
        assert_eq!(code, 4);
    }
}

use std::process::Command;

#[derive(Debug, Clone)]
pub struct Step {
    pub program: String,
    pub arguments: Vec<String>,
}

pub trait Runner {
    fn run(&self, step: &Step) -> Result<String, String>; //~

    fn dry_run(&self, step: &Step) -> String {
        format!("{} {}", step.program, step.arguments.join(" "))
    }
}

pub struct Shell;

impl Runner for Shell {
    fn run(&self, step: &Step) -> Result<String, String> { //~
        let output = Command::new(&step.program)
            .args(&step.arguments)
            .output()
            .map_err(|error| error.to_string())?; //?
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned()) //?
        }
    }
}

pub fn run_all(
    runner: &dyn Runner,
    steps: &[Step],
) -> Result<Vec<String>, (usize, String)> { //?
    let one = |(index, step)| runner.run(step).map_err(|error| (index, error));
    steps.iter().enumerate().map(one).collect()
}

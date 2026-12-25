use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Task {
    pub needs: Vec<String>,
    pub shell: String,
}

/// Works out what `make` would do, without doing it.
pub fn plan<'a>(tasks: &'a BTreeMap<String, Task>, goal: &'a str) -> Result<Vec<&'a str>, String> {
    fn visit<'a>(
        tasks: &'a BTreeMap<String, Task>,
        name: &'a str,
        seen: &mut Vec<&'a str>,
        script: &mut Vec<&'a str>,
    ) -> Result<(), String> {
        if seen.contains(&name) {
            return Ok(());
        }
        seen.push(name);
        let task = tasks.get(name).ok_or_else(|| format!("no task named {name}"))?;
        for need in &task.needs {
            visit(tasks, need, seen, script)?;
        }
        script.push(&task.shell);
        Ok(())
    }

    let mut script = Vec::new();
    visit(tasks, goal, &mut Vec::new(), &mut script)?;
    Ok(script)
}

pub fn dry_run(script: &[&str]) -> String {
    script.iter().map(|line| format!("sh -c \"{line}\"\n")).collect()
}

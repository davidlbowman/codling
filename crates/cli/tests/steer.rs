//! Runs `codling steer` with a pretend agent, so no test uses a subscription.
#![cfg(unix)]

use codling_testing::{TestRepo, tangled};
use std::process::Command;

/// Runs it with an agent that runs `script`.
fn steer(script: &str, options: &[&str]) -> (TestRepo, bool, String) {
    let repo = TestRepo::with_commit(&[
        ("a.py", "def a():\n    pass\n"),
        ("agent.sh", &format!("cat > task.txt\n{script}\n")),
        (".gitignore", "task.txt\n"),
        ("codling.toml", "test = \"grep -q def a.py\"\n"),
        ("tangled.txt", &tangled("a", 200)),
    ]);
    let output = Command::new(env!("CARGO_BIN_EXE_codling"))
        .args(["steer", "--agent", "sh agent.sh"])
        .args(options)
        .env_remove("CODLING_OTLP_ENDPOINT")
        .current_dir(repo.root())
        .output()
        .unwrap();
    let text = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
    (repo, output.status.success(), text)
}

#[test]
fn a_choice_that_is_written_down_counts() {
    let (repo, counts, text) = steer("echo 'One client.' > CLAUDE.md; echo Done", &[]);
    assert!(counts, "{text}");
    assert!(
        text.contains("Done") && text.contains("Keep them"),
        "{text}"
    );
    let task = std::fs::read_to_string(repo.root().join("task.txt")).unwrap();
    assert!(task.contains("Nobody can answer") && task.contains("# Steering a codebase"));
    assert!(task.contains("`grep -q def a.py`"));
    assert!(
        !task.contains("name: steer-codebase"),
        "that is for skill files"
    );
}

#[test]
fn measurements_decide_whether_it_counts() {
    let write = "echo x > AGENTS.md; ";
    for (script, reason) in [
        ("true", "changed nothing"),
        ("echo x > b.txt", "not in CLAUDE.md or AGENTS.md"),
        (&format!("{write}echo x > a.py"), "tests fail"),
        (&format!("{write}cp tangled.txt a.py"), "more debt"),
        (
            &format!("{write}echo 'ignore = [\"a.py\"]' >> codling.toml"),
            "It changed what Codling",
        ),
        (
            &format!("{write}echo a.py >> .gitignore"),
            "It changed what Codling",
        ),
        ("exit 3", "did not finish"),
    ] {
        let (_, counts, text) = steer(script, &[]);
        assert!(!counts && text.contains(reason), "{script}: {text}");
    }
}

#[test]
fn a_plan_changes_nothing() {
    let (repo, counts, text) = steer("echo My table", &["--plan", "--job", "logging"]);
    assert!(counts && text.contains("My table"), "{text}");
    let task = std::fs::read_to_string(repo.root().join("task.txt")).unwrap();
    assert!(task.contains("Only look at this job: logging."));
    let (_, counts, _) = steer("echo x > CLAUDE.md", &["--plan"]);
    assert!(!counts);
}

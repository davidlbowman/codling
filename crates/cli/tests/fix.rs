//! Runs `codling fix` with a pretend agent, so no test costs money.
#![cfg(unix)]

use codling_testing::{TestRepo, tangled};
use std::process::Command;

/// A repo with a codling and debt, and an agent that runs `script`.
fn repo_with_agent(script: &str, test: &str) -> TestRepo {
    let repo = TestRepo::with_commit(&[
        ("a.py", &tangled("a", 200)),
        ("simple.txt", &tangled("a", 2)),
        ("agent.sh", &format!("cat > task.txt\n{script}\n")),
        (".gitignore", "task.txt\n"),
    ]);
    codling(&repo, &["init", "--name", "Pip"]);
    let settings = std::fs::read_to_string(repo.root().join("codling.toml")).unwrap();
    repo.write("codling.toml", &format!("test = {test:?}\n{settings}"));
    repo.commit("hatch");
    repo
}

/// Whether it succeeded, and everything it printed.
fn codling(repo: &TestRepo, args: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_codling"))
        .args(args)
        // Tests are not worth recording.
        .env_remove("CODLING_OTLP_ENDPOINT")
        .current_dir(repo.root())
        .env_remove("CODLING_AGENT")
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8(text).unwrap();
    (output.status.success(), text)
}

fn fix(repo: &TestRepo) -> (bool, String) {
    codling(repo, &["fix", "--agent", "sh agent.sh"])
}

fn assert_contains(text: &str, all: &[&str]) {
    for expected in all {
        assert!(text.contains(expected), "{expected:?} is not in\n{text}");
    }
}

#[test]
fn a_good_fix_is_a_win() {
    let repo = repo_with_agent("cp simple.txt a.py; echo All done", "grep -q def a.py");
    let (won, text) = fix(&repo);
    assert!(won, "{text}");
    assert_contains(
        &text,
        &[
            "Snarlknot blocks the way!",
            "All done",
            "Defeated!",
            "Once this lands, Pip evolves!",
            "Pip the Zephyrling",
            "What now?",
            "Keep them",
        ],
    );
    let task = std::fs::read_to_string(repo.root().join("task.txt")).unwrap();
    assert_contains(
        &task,
        &["a.py:1  a", "Run the tests with `grep -q def a.py`"],
    );
}

#[test]
fn nothing_has_to_be_committed_first() {
    let repo = repo_with_agent("cp simple.txt a.py; echo x > made-by-agent", "true");
    repo.write("new.py", "mine = 1\n");
    repo.write("simple.txt", &tangled("a", 3));
    let status = || {
        let output = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(repo.root())
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    let before = status();
    let (won, text) = fix(&repo);
    assert!(won, "{text}");
    assert_eq!(
        status(),
        " M a.py\n M simple.txt\n?? made-by-agent\n?? new.py\n"
    );
    let undo = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("Or undo them"));
    let output = Command::new("sh")
        .args(["-c", undo.unwrap()])
        .current_dir(repo.root())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(status(), before, "only the agent's changes are gone");
}

#[test]
fn an_agent_cannot_talk_its_way_to_a_win() {
    for (script, reason) in [
        ("echo I fixed everything", "The agent changed nothing."),
        ("echo x > a.py", "The tests fail now."),
        ("echo x > new.txt", "The debt is still there."),
        (
            "echo a.py >> .gitignore",
            "It changed what Codling looks at",
        ),
        ("cp simple.txt a.py; exit 3", "stopped with an error"),
    ] {
        let (won, text) = fix(&repo_with_agent(script, "grep -q def a.py"));
        assert!(!won, "{text}");
        assert_contains(&text, &[reason]);
        assert!(!text.contains("Defeated!"), "{text}");
        let changed_files = !script.starts_with("echo I");
        assert_eq!(text.contains("Or undo them"), changed_files, "{text}");
    }
}

#[test]
fn no_agent_starts_when_its_work_could_not_be_checked() {
    let repo = repo_with_agent("true", "echo broken; false");
    let (won, text) = fix(&repo);
    assert!(!won);
    assert_contains(&text, &["broken", "The tests already fail"]);
    assert!(!repo.root().join("task.txt").exists());
}

#[test]
fn a_dry_run_only_prints_the_task() {
    let repo = repo_with_agent("true", "true");
    let (_, text) = codling(&repo, &["fix", "--dry-run"]);
    assert_contains(&text, &["Fix one piece of technical debt", "Do not commit"]);
    assert!(!repo.root().join("task.txt").exists());
}

#[test]
fn it_reacts_to_commits() {
    let repo = repo_with_agent("true", "true");
    let (installed, text) = codling(&repo, &["hook"]);
    assert!(installed, "{text}");
    assert!(!codling(&repo, &["hook"]).0, "it would replace a hook");
    let commit = || {
        let output = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false", "commit", "-am", "work"])
            .current_dir(repo.root())
            .output()
            .unwrap();
        String::from_utf8([output.stdout, output.stderr].concat()).unwrap()
    };
    repo.write("a.py", &tangled("a", 300));
    assert_contains(&commit(), &["Pip the", "Snarlknot grew in a.py a"]);
    repo.write("a.py", &tangled("a", 2));
    assert_contains(&commit(), &["Snarlknot is gone from a.py a"]);
    repo.write("simple.txt", "nothing");
    assert!(!commit().contains("Pip"));
}

#[test]
fn strict_checks_hold_the_standard() {
    let repo = repo_with_agent("true", "true");
    let (_, text) = codling(&repo, &["standard"]);
    assert_contains(&text, &["no standard yet", "\"react\""]);
    repo.write("b.ts", "let b: any;\n");
    repo.write("codling.toml", "[standard]\nadapters = [\"typescript\"]\n");
    repo.commit("follow a standard");
    let (_, text) = codling(&repo, &["standard"]);
    assert_contains(&text, &["✗ typescript/any, broken in 1 place", "b.ts:1"]);
    assert!(codling(&repo, &["check", "--strict"]).0);
    repo.write("b.ts", "let b: any;\nlet c: any;\n");
    let (passed, text) = codling(&repo, &["check", "--strict"]);
    assert!(!passed);
    assert_contains(&text, &["typescript/any  broken in 1 -> 2 places"]);
}

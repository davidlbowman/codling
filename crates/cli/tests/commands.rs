//! Runs the real program, the way people and agents do.

use codling_testing::{TestRepo, tangled};
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn codling(repo: &TestRepo, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_codling"))
        .args(args)
        // Tests are not worth recording.
        .env_remove("CODLING_OTLP_ENDPOINT")
        .current_dir(repo.root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // Commands that do not read input may already have closed it.
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    child.wait_with_output().unwrap()
}

/// What a command that should succeed prints.
fn printed(repo: &TestRepo, args: &[&str]) -> String {
    let output = codling(repo, args, "");
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn repo_with_debt() -> TestRepo {
    TestRepo::with_commit(&[("a.py", &tangled("a", 30))])
}

#[test]
fn an_egg_hatches_once() {
    let repo = repo_with_debt();
    assert!(printed(&repo, &[]).contains("An egg!"));
    assert!(printed(&repo, &["init", "--name", "Pip"]).contains("It's Pip the Sproutling!"));
    assert!(printed(&repo, &[]).contains("Pip the Sproutling"));
    assert!(printed(&repo, &["badge"]).starts_with("<svg"));
    let again = codling(&repo, &["init"], "");
    assert!(!again.status.success());
    assert!(String::from_utf8_lossy(&again.stderr).contains("already hatched"));
}

#[test]
fn only_strict_checks_fail_when_debt_gets_worse() {
    let repo = repo_with_debt();
    repo.write("a.py", &tangled("a", 40));
    assert!(printed(&repo, &["check"]).contains("weaker"));
    assert!(printed(&repo, &["check", "--markdown"]).contains("**Worse**"));
    assert!(!codling(&repo, &["check", "--strict"], "").status.success());
    repo.write("a.py", &tangled("a", 5));
    assert!(printed(&repo, &["check", "--strict"]).contains("stronger"));
    assert!(printed(&repo, &[]).contains("Defeated!"));
}

#[test]
fn work_orders_can_be_filtered_and_read_by_programs() {
    let repo = repo_with_debt();
    let order = printed(&repo, &["next"]);
    for expected in [
        "Target  a.py:1  a\n",
        "Why     complexity 30 (limit 12)\n",
        "Kind    tangled, effort S\n",
        "Plan    1. Add tests that pin what a does today\n",
        "        2. Extract steps that make sense on their own, not arbitrary pieces\n",
        "Done    1. All tests pass\n",
    ] {
        assert!(order.contains(expected), "{expected:?} is not in\n{order}");
    }
    assert!(printed(&repo, &["next", "--kind", "unused"]).contains("Nothing to fix"));
    assert!(printed(&repo, &["next", "--json"]).contains("\"kind\": \"tangled\""));
    let unknown = codling(&repo, &["next", "--kind", "ugly"], "");
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("use one of tangled, copied"));
}

#[test]
fn every_report_works_on_a_path() {
    let repo = repo_with_debt();
    let root = repo.root().to_string_lossy().into_owned();
    for command in ["scan", "debt", "team"] {
        assert!(printed(&repo, &[command, &root, "--top", "3"]).contains('1'));
    }
}

#[test]
fn agents_can_ask_for_work() {
    let repo = repo_with_debt();
    let input = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"next_debt","arguments":{"kind":"tangled"}}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"next_debt","arguments":{"kind":"ugly"}}}
{"jsonrpc":"2.0","id":4,"method":"nonsense"}
not json
"#;
    let output = codling(&repo, &["mcp"], input);
    let replies = String::from_utf8(output.stdout).unwrap();
    let replies: Vec<&str> = replies.lines().collect();
    let expected = [
        "next_debt",
        "a.py",
        "use one of tangled",
        "unknown method nonsense",
        "-32700",
    ];
    assert_eq!(replies.len(), expected.len(), "notifications get no reply");
    for (reply, expected) in replies.iter().zip(expected) {
        assert!(reply.contains(expected), "{reply}");
    }
}

/// A team that changes its mind only has to change the rule.
#[test]
fn a_new_direction_holds_right_away() {
    let rule = |banned: &str| {
        format!(
            "[[rules]]\nname = \"one-client\"\nwhy = \"w\"\nfix = \"f\"\nlanguages = [\"python\"]\n\
             query = '''(call function: (identifier) @name (#eq? @name \"{banned}\")) @here'''\n"
        )
    };
    let settings = "[standard]\nadapters = [\"team.toml\"]\n";
    let repo = TestRepo::with_commit(&[
        ("codling.toml", settings),
        ("team.toml", &rule("new_client")),
        ("a.py", "old_client()\nold_client()\n"),
    ]);
    let is_allowed = |code: &str| {
        repo.write("a.py", code);
        codling(&repo, &["check", "--strict"], "").status.success()
    };
    assert!(!is_allowed("old_client()\nnew_client()\n"));

    repo.write("team.toml", &rule("old_client"));
    assert!(is_allowed("old_client()\nnew_client()\n"));
    assert!(!is_allowed("old_client()\nold_client()\nold_client()\n"));
}

#[test]
fn the_skill_is_added_once_and_never_replaced() {
    let repo = repo_with_debt();
    assert!(printed(&repo, &["skill"]).contains("/steer-codebase"));
    let path = repo.root().join(".claude/skills/steer-codebase/SKILL.md");
    let skill = std::fs::read_to_string(&path).unwrap();
    assert!(skill.starts_with("---\nname: steer-codebase\n"));
    std::fs::write(&path, "ours").unwrap();
    assert!(!codling(&repo, &["skill"], "").status.success());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "ours");
}

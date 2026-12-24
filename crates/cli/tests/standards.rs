//! Choosing, holding, changing and dropping standards.

use codling_testing::TestRepo;
use std::fs;
use std::process::Command;

const CLIENT: &str = r#"# Ask the platform team.
job = "Calling other services"
why = "One place handles errors"
languages = ["python"]

[ways.old]
how = "old_client()"
query = '(call function: (identifier) @name (#eq? @name "old_client")) @here'

[ways.new]
how = "Use new_client()"
query = '(call function: (identifier) @name (#eq? @name "new_client")) @here'
"#;

fn codling(repo: &TestRepo, args: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_codling"))
        .args(args)
        .env_remove("CODLING_OTLP_ENDPOINT")
        .current_dir(repo.root())
        .output()
        .unwrap();
    let text = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
    (output.status.success(), text)
}

fn run(repo: &TestRepo, args: &[&str]) -> String {
    let (worked, text) = codling(repo, args);
    assert!(worked, "{text}");
    text
}

fn read(repo: &TestRepo, path: &str) -> String {
    fs::read_to_string(repo.root().join(path)).unwrap()
}

fn repo_with_mixed_clients() -> TestRepo {
    TestRepo::with_commit(&[
        ("standards/client.toml", CLIENT),
        ("a.py", "old_client()\nold_client()\nnew_client()\n"),
    ])
}

#[test]
fn it_goes_from_mixed_to_chosen_to_held_to_changed() {
    let repo = repo_with_mixed_clients();
    let is_held = |code: &str| {
        repo.write("a.py", code);
        codling(&repo, &["check", "--strict"]).0
    };
    let mixed = run(&repo, &["standard"]);
    assert!(mixed.contains("not decided"), "{mixed}");
    assert!(
        mixed.contains("codling standard use client WAY    (new or old)"),
        "{mixed}"
    );
    assert!(is_held("old_client()\nold_client()\nold_client()\n"));
    repo.write("a.py", "old_client()\nold_client()\nnew_client()\n");

    let chosen = run(&repo, &["standard", "use", "client", "new"]);
    assert!(chosen.contains("2 places left"), "{chosen}");
    assert!(chosen.contains("a.py:1") && !chosen.contains("a.py:3"));
    let file = read(&repo, "standards/client.toml");
    assert!(file.starts_with("# Ask the platform team.\njob = "));
    assert!(read(&repo, "CLAUDE.md").contains(
        "- **Calling other services:** Use new_client(). Not old_client(). One place handles"
    ));

    assert!(is_held("old_client()\nnew_client()\nnew_client()\n"));
    assert!(!is_held("old_client()\nold_client()\nold_client()\n"));

    let changed = run(&repo, &["standard", "use", "client", "old"]);
    assert!(changed.contains("old from now on, not new"), "{changed}");
    assert!(is_held("old_client()\nold_client()\nold_client()\n"));
    assert!(!is_held("new_client()\nnew_client()\n"));
}

#[test]
fn dropping_one_leaves_nothing_behind() {
    let repo = repo_with_mixed_clients();
    repo.write("CLAUDE.md", "# Ours\n");
    run(&repo, &["standard", "use", "client", "new"]);
    assert!(read(&repo, "CLAUDE.md").contains("new_client"));
    let text = run(&repo, &["standard", "remove", "client"]);
    assert!(text.contains("no standards yet"), "{text}");
    assert_eq!(read(&repo, "CLAUDE.md").trim(), "# Ours");
    let (worked, text) = codling(&repo, &["standard", "remove", "client"]);
    assert!(!worked && text.contains("no standard client"), "{text}");
}

#[test]
fn others_standards_are_copied_with_their_origin() {
    let theirs = repo_with_mixed_clients();
    let ours = TestRepo::with_commit(&[("b.ts", "let a: any;\n")]);
    run(&ours, &["standard", "add", theirs.root().to_str().unwrap()]);
    let copied = read(&ours, "standards/client.toml");
    let first = copied.lines().next().unwrap();
    assert!(
        first.starts_with("from = ") && first.contains('@'),
        "{first}"
    );
    assert!(!first.contains('/'), "paths can be private: {first}");

    let text = run(&ours, &["standard", "add", "typescript"]);
    assert!(
        text.contains("Added standards/typescript-any.toml"),
        "{text}"
    );
    assert!(text.contains("b.ts:1"), "{text}");
    let again = run(&ours, &["standard", "add", "typescript-any"]);
    assert!(again.contains("Kept your own typescript-any"), "{again}");
    let (worked, text) = codling(&ours, &["standard", "add", "vue"]);
    assert!(!worked && text.contains("react-many-states"), "{text}");
}

#[test]
fn a_broken_file_adds_nothing() {
    let repo = TestRepo::with_commit(&[("a.py", "x = 1\n")]);
    let theirs = TestRepo::with_files(&[("good.toml", CLIENT), ("worse.toml", "job = 1")]);
    let (worked, text) = codling(&repo, &["standard", "add", theirs.root().to_str().unwrap()]);
    assert!(!worked && text.contains("standard worse"), "{text}");
    assert!(!repo.root().join("standards").exists());
}

#[test]
fn strict_checks_want_agents_to_know() {
    let repo = repo_with_mixed_clients();
    run(&repo, &["standard", "use", "client", "new"]);
    assert!(codling(&repo, &["check", "--strict"]).0);
    let file = read(&repo, "standards/client.toml");
    repo.write(
        "standards/client.toml",
        &file.replace("Use new", "Call new"),
    );
    let (held, text) = codling(&repo, &["check", "--strict"]);
    assert!(!held && text.contains("codling standard sync"), "{text}");
    run(&repo, &["standard", "sync"]);
    assert!(codling(&repo, &["check", "--strict"]).0);
}

#[test]
fn old_code_moves_without_an_agent() {
    let movable = CLIENT.replace(
        "how = \"old_client()\"",
        "how = \"old_client()\"\nrewrite = \"new_client()\"",
    );
    let repo = TestRepo::with_commit(&[
        ("standards/client.toml", &movable),
        ("a.py", "old_client()\nold_client()\nnew_client()\n"),
    ]);
    let (worked, text) = codling(&repo, &["standard", "move", "client"]);
    assert!(!worked && text.contains("choose a way first"), "{text}");
    let text = run(&repo, &["standard", "use", "client", "new"]);
    assert!(text.contains("codling standard move client"), "{text}");
    let text = run(&repo, &["standard", "move", "client", "--dry-run"]);
    assert!(text.contains("2 places would move"), "{text}");
    assert!(read(&repo, "a.py").contains("old_client"));
    let text = run(&repo, &["standard", "move", "client"]);
    assert!(
        text.contains("Moved 2 places") && text.contains("done"),
        "{text}"
    );
    assert_eq!(read(&repo, "a.py"), "new_client()\n".repeat(3));
}

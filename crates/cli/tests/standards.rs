//! Choosing, holding, changing and dropping standards.

use codling_testing::TestRepo;
use std::fs;
use std::process::Command;

const CLIENT: &str = r#"# Ask the platform team.
intent = "Errors are handled once."
options = ["old", "new"]

[find.old]
languages = ["python"]
query = '(call function: (identifier) @name (#eq? @name "old_client")) @here'

[find.new]
languages = ["python"]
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
        ("codling/client.toml", CLIENT),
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
        mixed.contains("codling standard use client WAY    (old or new)"),
        "{mixed}"
    );
    assert!(is_held("old_client()\nold_client()\nold_client()\n"));
    repo.write("a.py", "old_client()\nold_client()\nnew_client()\n");

    let chosen = run(&repo, &["standard", "use", "client", "new"]);
    assert!(chosen.contains("2 places left"), "{chosen}");
    assert!(chosen.contains("a.py:1") && !chosen.contains("a.py:3"));
    let file = read(&repo, "codling/client.toml");
    assert!(file.starts_with("# Ask the platform team.\nintent = \"Errors are handled once.\"\nuse = \"new\"\nban = [\"old\"]\n"));
    assert!(read(&repo, "CLAUDE.md").contains(
        "- **Errors are handled once.** Everywhere: use `new`, not `old`. (`codling/client.toml`)"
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
    assert!(read(&repo, "CLAUDE.md").contains("use `new`"));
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
    let copied = read(&ours, "codling/client.toml");
    let first = copied.lines().next().unwrap();
    assert!(
        first.starts_with("from = ") && first.contains('@'),
        "{first}"
    );
    assert!(!first.contains('/'), "paths can be private: {first}");

    let text = run(&ours, &["standard", "add", "typescript"]);
    assert!(text.contains("Added codling/typescript-any.toml"), "{text}");
    assert!(text.contains("b.ts:1"), "{text}");
    let again = run(&ours, &["standard", "add", "typescript-any"]);
    assert!(again.contains("Kept your own typescript-any"), "{again}");
    let (worked, text) = codling(&ours, &["standard", "add", "vue"]);
    assert!(!worked && text.contains("react-many-states"), "{text}");
}

#[test]
fn a_broken_file_adds_nothing() {
    let repo = TestRepo::with_commit(&[("a.py", "x = 1\n")]);
    let theirs = TestRepo::with_files(&[("good.toml", CLIENT), ("worse.toml", "ban = 1")]);
    let (worked, text) = codling(&repo, &["standard", "add", theirs.root().to_str().unwrap()]);
    assert!(!worked && text.contains("standard worse"), "{text}");
    assert!(!repo.root().join("codling").exists());
}

#[test]
fn strict_checks_want_agents_to_know() {
    let repo = repo_with_mixed_clients();
    run(&repo, &["standard", "use", "client", "new"]);
    assert!(codling(&repo, &["check", "--strict"]).0);
    let file = read(&repo, "codling/client.toml");
    repo.write("codling/client.toml", &format!("in = [\"*.py\"]\n{file}"));
    let (held, text) = codling(&repo, &["check", "--strict"]);
    assert!(!held && text.contains("codling standard sync"), "{text}");
    run(&repo, &["standard", "sync"]);
    assert!(codling(&repo, &["check", "--strict"]).0);
}

#[test]
fn old_code_moves_without_an_agent() {
    let movable = CLIENT.replace(
        "\n\n[find.new]",
        "\nrewrite = \"new_client()\"\n\n[find.new]",
    );
    let repo = TestRepo::with_commit(&[
        ("codling/client.toml", &movable),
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

#[test]
fn another_tool_can_hold_a_standard() {
    let check = "intent = \"i\"\nin = [\"*.py\"]\ncheck = \"grep -q new_client a.py\"\n";
    let repo = TestRepo::with_commit(&[("codling/tool.toml", check), ("a.py", "new_client()\n")]);
    run(&repo, &["standard", "sync"]);
    assert!(
        read(&repo, "CLAUDE.md")
            .contains("- **i.** In `*.py`: `grep -q new_client a.py` has to pass.")
    );
    run(&repo, &["check", "--strict"]);
    repo.write("a.py", "x = 1\n");
    run(&repo, &["check"]);
    let (held, text) = codling(&repo, &["check", "--strict"]);
    assert!(!held && text.contains("tool is not held"), "{text}");
}

/// Nobody has to read all of the output.
#[test]
#[cfg(unix)]
fn output_can_be_cut_off() {
    let repo = repo_with_mixed_clients();
    let script = "\"$0\" standard | true; test ${PIPESTATUS[0]} = 0";
    let output = Command::new("bash")
        .args(["-c", script, env!("CARGO_BIN_EXE_codling")])
        .current_dir(repo.root())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn onboarding_writes_down_what_fits() {
    let package = |name: &str| format!("[package]\nname = \"{name}\"\n");
    let clock = "pub fn now() { std::time::Instant::now(); }\n";
    let print = "pub fn f() { println!(); x.unwrap(); }\n";
    let repo = TestRepo::with_commit(&[
        ("a/Cargo.toml", &package("a")),
        ("a/src/lib.rs", print),
        ("a/src/clock.rs", clock),
        ("b/Cargo.toml", &package("b")),
        ("b/src/lib.rs", print),
    ]);
    let plan = run(&repo, &["onboard", "--dry-run"]);
    assert!(plan.contains("Nothing changed") && !repo.root().join("codling").exists());

    let text = run(&repo, &["onboard"]);
    assert!(
        text.contains("Nothing but a/src/clock.rs reads the clock"),
        "{text}"
    );
    assert!(text.contains("rust-unwrap  2 places"), "{text}");
    assert!(
        text.contains("rust-printing  2 places in 2 files"),
        "{text}"
    );
    assert!(read(&repo, "CLAUDE.md").contains("rust-clock.toml"));
    assert!(read(&repo, "codling/rust-clock.toml").starts_with("from = "));
    assert!(
        codling(&repo, &["check", "--strict"]).0,
        "old code can stay"
    );
    repo.write("b/src/new.rs", clock);
    assert!(!codling(&repo, &["check", "--strict"]).0, "new code cannot");

    let skipped = run(&repo, &["standard", "add", "rust-printing"]);
    assert!(skipped.contains("--home PATH"), "{skipped}");
    let homes = [
        "standard",
        "add",
        "rust-printing",
        "--home",
        "a/src/lib.rs",
        "--home",
        "./b/src/",
    ];
    run(&repo, &homes);
    let printing = read(&repo, "codling/rust-printing.toml");
    assert!(
        printing.contains(r#"except = ["a/src/lib.rs", "b/src"]"#),
        "{printing}"
    );
    let again = run(&repo, &["onboard"]);
    assert!(
        again.contains("Added 0") && again.contains("Kept your own"),
        "{again}"
    );
}

#[test]
fn clippy_finds_and_fixes_what_its_lints_are_about() {
    let copies = "intent = \"i\"\nban = [\"clippy::implicit_clone\", \"rust::unused_mut\"]\n";
    let old = "pub fn f(a: &PathBuf) -> PathBuf {\n    a.to_path_buf()\n}\n";
    let tests = "#[cfg(test)]\nmod tests {\n    use super::*;\n    fn g(a: &PathBuf) -> PathBuf {\n        a.to_path_buf()\n    }\n}\n";
    let code = format!("use std::path::PathBuf;\n{old}{tests}");
    let repo = TestRepo::with_commit(&[
        (
            "Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2024\"\n",
        ),
        ("codling/copies.toml", copies),
        (".gitignore", "target\nCargo.lock\nCLAUDE.md\n"),
        ("src/lib.rs", &code),
    ]);
    run(&repo, &["standard", "sync"]);
    assert!(
        read(&repo, "CLAUDE.md")
            .contains("`clippy::implicit_clone` or `rust::unused_mut` finds nothing")
    );
    let text = run(&repo, &["standard"]);
    assert!(
        text.contains("1 place left") && text.contains("src/lib.rs:3"),
        "{text}"
    );
    run(&repo, &["check", "--strict"]);
    repo.write(
        "src/lib.rs",
        &format!("{code}{}", old.replace("fn f", "fn h")),
    );
    let (held, text) = codling(&repo, &["check", "--strict"]);
    assert!(
        !held && text.contains("copies  1 -> 2 old places"),
        "{text}"
    );

    let before = read(&repo, "src/lib.rs");
    let text = run(&repo, &["standard", "move", "copies", "--dry-run"]);
    assert!(text.contains("2 places would move"), "{text}");
    assert_eq!(read(&repo, "src/lib.rs"), before);
    let text = run(&repo, &["standard", "move", "copies"]);
    assert!(
        text.contains("Moved 2 places") && text.contains("done"),
        "{text}"
    );
    let after = read(&repo, "src/lib.rs");
    assert_eq!(after.matches("a.clone()").count(), 2, "{after}");
    assert!(after.contains(tests), "tests are left alone: {after}");

    repo.write("src/lib.rs", &before.replace('\n', "\r\n"));
    run(&repo, &["standard", "move", "copies"]);
    let moved = read(&repo, "src/lib.rs");
    assert_eq!(moved, after.replace('\n', "\r\n"), "line ends stay");

    repo.write("codling.toml", "clippy = \"cargo clippy --package a\"\n");
    assert!(run(&repo, &["standard"]).contains("done"));
    repo.write("codling.toml", "clippy = \"cargo nope\"\n");
    let (worked, text) = codling(&repo, &["standard"]);
    assert!(!worked && text.contains("`cargo nope` failed"), "{text}");
    repo.write("codling.toml", "");
    repo.write("Cargo.toml", "[package]\n");
    let (worked, text) = codling(&repo, &["standard"]);
    assert!(
        !worked && text.contains("set `clippy` in codling.toml"),
        "{text}"
    );
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"a\"\nedition = \"2024\"\n",
    );

    repo.write(
        "codling/copies.toml",
        "intent = \"i\"\nban = [\"clippy::nope\"]\n",
    );
    let (worked, text) = codling(&repo, &["standard"]);
    assert!(!worked && text.contains("clippy does not know"), "{text}");
}

#[test]
fn lints_can_be_new_to_a_repo_that_had_no_rust() {
    let repo = TestRepo::with_commit(&[("README.md", "hi\n")]);
    let ban = "intent = \"i\"\nban = [\"clippy::implicit_clone\"]\n";
    repo.write("codling/copies.toml", ban);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"a\"\nedition = \"2024\"\n",
    );
    let old = "pub fn f(a: &std::path::PathBuf) -> std::path::PathBuf {\n    a.to_path_buf()\n}\n";
    repo.write("src/lib.rs", old);
    run(&repo, &["standard", "sync"]);
    let (held, text) = codling(&repo, &["check", "--strict"]);
    assert!(
        !held && text.contains("copies  0 -> 1 old places"),
        "{text}"
    );
}

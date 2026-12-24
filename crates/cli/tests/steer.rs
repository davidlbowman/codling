//! Runs `codling steer` with a pretend agent, so no test uses a subscription.
#![cfg(unix)]

use codling_testing::{TestRepo, tangled};
use std::process::Command;

const DECIDE: &str = "mkdir standards; cp logging.txt standards/logging.toml; ";
const MOVE: &str = "sed -i.bak s/print/log/ a.py; rm a.py.bak; ";
const LOGGING: &str = r#"job = "Logging"
use = "log"
why = "w"
languages = ["python"]

[ways.log]
how = "Use log()"

[ways.print]
how = "print()"
query = '(call function: (identifier) @name (#eq? @name "print")) @here'
"#;

/// Runs it with an agent that runs `script`.
fn steer(script: &str, options: &[&str]) -> (TestRepo, bool, String) {
    steer_with(script, options, &[])
}

fn steer_with(
    script: &str,
    options: &[&str],
    more_files: &[(&str, &str)],
) -> (TestRepo, bool, String) {
    let agent = format!("cat > task.txt\n{script}\n");
    let tangled = tangled("a", 200);
    let files = [
        ("a.py", "def a():\n    print(1)\n"),
        ("agent.sh", &*agent),
        (".gitignore", "task.txt\n"),
        ("codling.toml", "test = \"grep -q def a.py\"\n"),
        ("logging.txt", LOGGING),
        ("tangled.txt", &*tangled),
    ];
    let repo = TestRepo::with_commit(&[&files, more_files].concat());
    let binary = env!("CARGO_BIN_EXE_codling");
    let output = Command::new(binary)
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
fn a_choice_that_moves_old_code_counts() {
    let script = format!("{DECIDE}{MOVE}codling standard sync; echo Done");
    let (repo, counts, text) = steer(&script, &[]);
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
    let decide_and = |rest: &str| format!("{DECIDE}{rest}");
    for (script, reason) in [
        ("true".into(), "changed nothing"),
        ("echo x > b.txt".into(), "No file in standards/"),
        (decide_and("codling standard sync"), "no old code moved"),
        (decide_and(MOVE), "Agents are not told"),
        (decide_and("echo x > a.py"), "tests fail"),
        (decide_and("cp tangled.txt a.py"), "more debt"),
        (
            decide_and("echo 'print(2)' >> a.py"),
            "more code that goes against a standard",
        ),
        (
            decide_and("echo 'ignore = [\"a.py\"]' >> codling.toml"),
            "It changed what Codling",
        ),
        (
            decide_and("echo a.py >> .gitignore"),
            "It changed what Codling",
        ),
        ("exit 3".into(), "did not finish"),
    ] {
        let (_, counts, text) = steer(&script, &[]);
        assert!(!counts && text.contains(reason), "{script}: {text}");
    }
}

#[test]
fn a_plan_leaves_the_choice_to_a_person() {
    let open = "mkdir standards; grep -v ^use logging.txt > standards/logging.toml; echo My advice";
    let options = ["--plan", "--job", "logging"];
    let (repo, counts, text) = steer(open, &options);
    assert!(counts && text.contains("My advice"), "{text}");
    assert!(
        text.contains("not decided") && text.contains("1  print"),
        "{text}"
    );
    assert!(
        text.contains("codling standard use logging WAY    (log or print)"),
        "{text}"
    );
    let task = std::fs::read_to_string(repo.root().join("task.txt")).unwrap();
    assert!(task.contains("Only look at this job: logging."));
    for (script, reason) in [
        (DECIDE, "decided something"),
        ("echo x > CLAUDE.md", "changed other files"),
        (
            "mkdir standards; echo x > standards/a.toml",
            "does not work",
        ),
        ("true", "changed nothing"),
    ] {
        let (_, counts, text) = steer(script, &options);
        assert!(!counts && text.contains(reason), "{script}: {text}");
    }
}

/// What Codling can move by itself does not need an agent.
#[test]
fn an_agent_only_gets_what_cannot_move_without_one() {
    let read = |repo: &TestRepo, path: &str| std::fs::read_to_string(repo.root().join(path));
    let with_rewrite = |rewrite: &str| {
        let query = "how = \"print()\"\nquery = '(call function: (identifier) @name (#eq? @name \"print\") arguments: (_) @all) @here'";
        let (start, _) = LOGGING.split_once("how = \"print()\"").unwrap();
        format!("{start}{query}\nrewrite = {rewrite:?}\n")
    };
    let steer = |rewrite: &str, more: &[(&str, &str)]| {
        let standard = with_rewrite(rewrite);
        let files = [&[("standards/logging.toml", standard.as_str())], more].concat();
        steer_with("codling standard sync", &[], &files)
    };
    let told = "<!-- codling:standards. Change standards/ and run `codling standard sync`, not this -->\n## Standards\n\nDo each of these one way, even where older code does not.\n\n- **Logging:** Use log(). Not print(). w.\n<!-- /codling:standards -->\n";

    let (repo, counts, text) = steer("log@all", &[("CLAUDE.md", told)]);
    assert!(counts && text.contains("No old code is left"), "{text}");
    assert!(read(&repo, "a.py").unwrap().contains("log(1)"));
    assert!(read(&repo, "task.txt").is_err(), "no agent ran");

    let (repo, _, text) = steer("log@all", &[]);
    assert!(text.contains("Moved 1 place"), "{text}");
    let task = read(&repo, "task.txt").unwrap();
    assert!(task.contains("Codling already moved"), "{task}");

    let failing = [("codling.toml", "test = \"grep -q print a.py\"\n")];
    let (repo, _, text) = steer("log@all", &failing);
    assert!(text.contains("broke the tests"), "{text}");
    assert!(read(&repo, "a.py").unwrap().contains("print(1)"));
}

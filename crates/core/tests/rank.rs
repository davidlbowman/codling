use codling_core::{History, Limits, is_test, rank, scan};
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn tangled(name: &str, branches: usize) -> String {
    format!("def {name}(x):\n{}", "    if x: pass\n".repeat(branches))
}

#[test]
fn code_that_changes_often_outranks_worse_code_nobody_touches() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    fs::write(root.join("quiet.py"), tangled("quiet", 30)).unwrap();
    fs::write(root.join("fine.py"), "def fine(): pass\n").unwrap();
    fs::write(root.join("test_quiet_library.py"), "").unwrap();
    fs::write(root.join("test_busy.py"), tangled("test", 90)).unwrap();
    for i in 0..8 {
        let source = format!("{}# {i}\n", tangled("busy", 20));
        fs::write(root.join("busy.py"), source).unwrap();
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", "change"]);
    }

    let history = History::read(root, "HEAD", 1000).unwrap();
    assert!(!history.shallow);
    let changes = history.changes();
    assert_eq!((changes["busy.py"], changes["quiet.py"]), (8, 1));

    let findings = rank(&scan(root), &changes, &Limits::default());
    let names: Vec<_> = findings
        .iter()
        .map(|f| f.functions[0].name.as_str())
        .collect();
    assert_eq!(names, ["busy", "quiet"]);
    assert_eq!(findings[0].test.as_deref(), Some("test_busy.py"));
    assert_eq!(findings[1].test, None);

    assert_eq!(History::read(root, "HEAD", 3).unwrap().commits.len(), 3);
}

#[test]
fn recognizes_tests_by_path() {
    for path in ["a/tests/b.rs", "x_test.go", "a/b.spec.ts", "test_a.py"] {
        assert!(is_test(path), "{path}");
    }
    for path in ["src/latest.rs", "contest/a.py", "src/attest.go"] {
        assert!(!is_test(path), "{path}");
    }
}

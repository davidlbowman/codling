use codling_core::{Fit, LIBRARY, Place, Settings, Standard, Standards, offers, with_homes};
use codling_testing::TestRepo;

/// `standard way:line` for every place that some standard knows.
fn found(repo: &TestRepo) -> Vec<String> {
    let standards = Standards::read(repo.root()).unwrap();
    let places = standards.places(repo.root(), &Settings::default());
    let show = |p: &Place| format!("{} {}:{}", p.standard, p.way, p.line);
    places.unwrap().iter().map(show).collect()
}

fn add_from_library(repo: &TestRepo, group: &str) {
    for (name, text) in LIBRARY.iter().filter(|(name, _)| name.starts_with(group)) {
        let text = with_homes(text, &["src/home.rs".to_string()]);
        repo.write(&format!("codling/{name}.toml"), &text);
    }
}

#[test]
fn react_standards_find_what_they_describe() {
    let states = "  const [a, setA] = useState(0);\n".repeat(6);
    let effects = "  React.useEffect(() => {});\n".repeat(3);
    let app = format!(
        "function App() {{
  const Inner = () => <b />;
  function Row() {{ return (<i />); }}
  const Title = <h1 />;
  const render = () => <b />;
{states}{effects}  useEffect(() => {{ const load = async () => {{ await fetch('/x'); }}; load(); }});
  return <p dangerouslySetInnerHTML={{x}} />;
}}
function Fine() {{ const [a] = useState(0); fetch('/y'); return <Row />; }}
"
    );
    for name in ["app.tsx", "app.jsx"] {
        let repo = TestRepo::with_files(&[(name, &app)]);
        add_from_library(&repo, "react");
        assert_eq!(
            found(&repo),
            [
                "react-component-in-component nested-component:2",
                "react-component-in-component nested-component:3",
                "react-fetch-in-effect fetch-in-effect:15",
                "react-many-effects more-than-3-effects:15",
                "react-many-states more-than-5-states:11",
                "react-raw-html dangerouslySetInnerHTML:16",
            ]
        );
    }
}

#[test]
fn typescript_standards_find_what_they_describe() {
    let source = "let a: any = 1;
let b = a as unknown as string;
let c = a as unknown;
// @ts-ignore
let d: Many = \"any\";
// Do not use @ts-ignore here
/* @ts-nocheck */
// @ts-expect-error it is fine
";
    let repo = TestRepo::with_files(&[("a.ts", source), ("a.test.ts", source)]);
    assert_eq!(found(&repo), [""; 0], "there are no standards yet");
    add_from_library(&repo, "typescript");
    assert_eq!(
        found(&repo),
        [
            "typescript-any any:1",
            "typescript-double-cast as-unknown-as:2",
            "typescript-silenced-error ts-ignore:4",
            "typescript-silenced-error ts-ignore:7",
        ]
    );
}

#[test]
fn rust_standards_find_what_they_describe() {
    let source = "use rusqlite::*;
fn a() -> Result<u8, String> { reqwest::get(x); }
fn b() -> std::io::Result<String> { std::time::Instant::now(); }
fn c() { x.unwrap(); x.lock().unwrap(); x.into_inner().unwrap(); x.expect(y); }
#[allow(unused)] fn d() { rand::random(); }
#[expect(unused)] fn e() { std::fs::read(x); std::env::var(x); }
fn f() { std::process::Command::new(x); std::process::exit(1); }
fn g() { println!(); dbg!(x); unsafe { h() } }
";
    let in_tests = "#[cfg(test)] mod tests { fn t() { x.unwrap(); println!(); } }\n";
    let source = format!("{source}{in_tests}");
    let repo = TestRepo::with_files(&[("src/a.rs", &source), ("src/home.rs", &source)]);
    add_from_library(&repo, "rust");
    let mut found = found(&repo);
    found.sort_by_key(|f| f.rsplit_once(':').map(|(_, line)| line.to_string()));
    // Those that are for all code count in both files.
    found.dedup();
    assert_eq!(
        found,
        [
            "rust-database rusqlite::*:1",
            "rust-http reqwest::*:2",
            "rust-string-errors result-with-string:2",
            "rust-clock std::time::Instant:3",
            "rust-unwrap unwrap:4",
            "rust-random rand::*:5",
            "rust-silenced-warnings allow:5",
            "rust-environment std::env::var:6",
            "rust-files std::fs:6",
            "rust-exit std::process::exit:7",
            "rust-processes std::process::Command:7",
            "rust-printing std::println!:8",
            "rust-unfinished std::dbg!:8",
            "rust-unsafe unsafe-block:8",
        ]
    );
}

/// What onboarding says about the clock, given the files that read it.
fn clock_fit(files: &[&str]) -> String {
    let manifest = |name: &str| format!("[package]\nname = \"{name}\"\n");
    let repo = TestRepo::with_files(&[
        ("core/Cargo.toml", &manifest("core")),
        ("core/src/lib.rs", "mod a;\n"),
        ("core/src/a.rs", ""),
        ("app/Cargo.toml", &manifest("app")),
        ("app/src/main.rs", "mod x;\n"),
        ("app/src/x/mod.rs", "mod y;\n"),
        ("app/src/x/y.rs", ""),
    ]);
    for file in files {
        repo.write(file, "fn f() { std::time::Instant::now(); }\n");
    }
    let mut offers = offers(repo.root(), &Settings::default(), |_| None)
        .unwrap()
        .into_iter();
    match offers.find(|o| o.name == "rust-clock").unwrap().fit {
        Fit::Fits { text, left } => {
            assert_eq!(left, 0);
            Standard::parse("rust-clock", &text)
                .unwrap()
                .except
                .join(" ")
        }
        Fit::Scattered { places, files } => format!("{places} in {files}"),
        Fit::Unused => "unused".into(),
        Fit::Unchecked => "unchecked".into(),
    }
}

#[test]
fn a_home_is_the_smallest_part_that_does_a_job_already() {
    for (files, expected) in [
        (&[][..], "unused"),
        (&["app/src/x/y.rs"], "app/src/x/y.rs"),
        (&["app/src/x/mod.rs"], "app/src/x"),
        (&["app/src/x/mod.rs", "app/src/x/y.rs"], "app/src/x"),
        (&["app/src/main.rs", "app/src/x/y.rs"], "app/src"),
        (&["app/src/main.rs", "core/src/a.rs"], "2 in 2"),
        (&["app/tests/a.rs", "core/src/a.rs"], "core/src/a.rs"),
    ] {
        assert_eq!(clock_fit(files), expected, "{files:?}");
    }
}

#[test]
fn a_whole_codebase_is_no_home() {
    let code = "fn f() { std::fs::read(x); }\n";
    let repo = TestRepo::with_files(&[
        ("Cargo.toml", "[package]\nname = \"a\"\n"),
        ("src/main.rs", code),
        ("src/a.rs", code),
    ]);
    let offers = offers(repo.root(), &Settings::default(), |_| None).unwrap();
    let files = offers.iter().find(|o| o.name == "rust-files").unwrap();
    assert!(matches!(
        files.fit,
        Fit::Scattered {
            places: 2,
            files: 2
        }
    ));
    assert!(offers.iter().all(|o| o.name.starts_with("rust-")));
}

const OUTPUT: &str = r#"
intent = "i"
in = ["*.py"]
except = ["scripts/"]
use = "logger"
ban = ["print"]

[find.logger]
languages = ["python"]
query = '(call function: (attribute object: (identifier) @name (#eq? @name "log"))) @here'

[find.print]
languages = ["python"]
query = '(call function: (identifier) @name (#eq? @name "print")) @here'
"#;

#[test]
fn every_way_is_counted_but_only_old_ones_count_against_it() {
    let repo = TestRepo::with_commit(&[
        ("codling/output.toml", OUTPUT),
        ("a.py", "x = 1\nprint(x)\n# print(x)\nlog.info(x)\n"),
        ("scripts/b.py", "print(1)\n"),
    ]);
    assert_eq!(found(&repo), ["output logger:4", "output print:2"]);

    let compare = || {
        let settings = Settings::default();
        let standards = Standards::read(repo.root()).unwrap();
        let before = standards.places_in_commit(repo.root(), "HEAD", &settings);
        let after = standards.places(repo.root(), &settings).unwrap();
        let changes = standards.compare(&before.unwrap(), &after);
        changes.first().map(|c| (c.before, c.after))
    };
    repo.rename("a.py", "c.py");
    assert_eq!(compare(), None, "moving code changes nothing");
    repo.write("c.py", "log.info(1)\nlog.info(2)\nlog.info(3)\n");
    assert_eq!(compare(), Some((1, 0)));
    repo.write(
        "codling/output.toml",
        &OUTPUT
            .replace("use = \"logger\"", "use = \"print\"")
            .replace("ban = [\"print\"]", "ban = [\"logger\"]"),
    );
    assert_eq!(compare(), Some((1, 3)), "the other way is old now");
    repo.write(
        "codling/output.toml",
        &OUTPUT
            .replace("use = \"logger\"", "options = [\"logger\", \"print\"]")
            .replace("ban = [\"print\"]", ""),
    );
    assert_eq!(compare(), None, "nothing is old until someone decides");
}

#[test]
fn a_standard_that_cannot_be_enforced_is_refused() {
    let query = |old: &str, new: &str| OUTPUT.replace(old, new);
    for (text, expected) in [
        (
            query(
                "(identifier) @name (#eq? @name \"p",
                "(idontexist) @name (#eq? @name \"p",
            ),
            "standard x: print: the query does not work for python",
        ),
        (query("@here", "@there"), "the query has no @here"),
        (query("[\"python\"]", "[]"), "at least one of `languages`"),
        (query("use = \"logger\"", ""), "logger has a `swap`"),
        (query("\"i\"", "\" \""), "say what it is for in `intent`"),
        (
            query("\"i\"", "\"a\\nb\""),
            "`intent` has to fit on one line",
        ),
        (
            query("\"i\"", "\"<home> i\""),
            "say which file or directory <home> is",
        ),
        ("in = [\"src\"]".into(), "it enforces nothing"),
        ("use = \"std::fs\"".into(), "it enforces nothing"),
        ("ban = [\"fetch\"]".into(), "only follow full names in Rust"),
        (
            "ban = [\"std::a b\"]".into(),
            "only follow full names in Rust",
        ),
        (
            "ban = [\"a::b\"]\nuse = \"a::b\"".into(),
            "a::b is there twice",
        ),
        ("options = [\"a::b\"]".into(), "not a choice"),
        (
            "options = [\"a::b\", \"a::c\"]\nban = [\"a::d\"]".into(),
            "before deciding",
        ),
        (
            "ban = [\"a::b\"]\nwhy = \"x\"".into(),
            "unknown field `why`",
        ),
    ] {
        let text = match text.contains("intent") {
            true => text,
            false => format!("intent = \"i\"\n{text}"),
        };
        let message = Standard::parse("x", &text).unwrap_err().to_string();
        assert!(message.contains(expected), "{message}");
    }
    assert!(Standard::parse("x", "intent = \"i\"\ncheck = \"true\"").is_ok());
}

fn rewritten(standard: &str, path: &str, source: &str) -> Option<(String, usize)> {
    let repo = TestRepo::with_files(&[("codling/s.toml", standard), (path, source)]);
    let standards = Standards::read(repo.root()).unwrap();
    let settings = Settings::default();
    let mut files = standards.rewrite("s", repo.root(), &settings).unwrap();
    files.pop().map(|file| (file.text, file.moved))
}

const FETCH: &str = r#"
intent = "i"
ban = ["fetch"]

[find.fetch]
languages = ["typescript"]
query = '(call_expression function: (identifier) @f (#eq? @f "fetch") arguments: (arguments . (_) @url (_)* @rest)) @here'
rewrite = "request(@url)"
import = 'import { request } from "@/api";'
"#;

#[test]
fn old_code_moves_without_an_agent() {
    let source =
        "// License\nimport a from \"a\";\n\nconst b = fetch(fetch(\"/x\"));\nfetch(`/y`);\n";
    let (text, moved) = rewritten(FETCH, "a.ts", source).unwrap();
    assert_eq!(moved, 3, "nested ones too");
    assert_eq!(
        text,
        "// License\nimport a from \"a\";\nimport { request } from \"@/api\";\n\n\
         const b = request(request(\"/x\"));\nrequest(`/y`);\n"
    );
    assert_eq!(rewritten(FETCH, "a.ts", &text), None, "twice is the same");
    let without_imports = "#!/usr/bin/env node\n// License\nfetch(1);\n";
    let (text, _) = rewritten(FETCH, "a.ts", without_imports).unwrap();
    assert!(text.ends_with("// License\nimport { request } from \"@/api\";\nrequest(1);\n"));
}

#[test]
fn code_it_cannot_move_safely_is_left_alone() {
    let source = "fetch(1);\n";
    let broken = FETCH.replace("request(@url)", "request(@url");
    assert_eq!(
        rewritten(&broken, "a.ts", source),
        None,
        "it would not parse"
    );
    let endless = FETCH.replace("request(@url)", "fetch(@url)");
    assert_eq!(rewritten(&endless, "a.ts", source), None, "it stays old");
    let undecided = FETCH.replace("ban = [\"fetch\"]", "options = [\"fetch\", \"a::b\"]");
    assert_eq!(rewritten(&undecided, "a.ts", source), None);
    let typo = FETCH.replace("(@url)", "(@uri)");
    let message = Standard::parse("s", &typo).unwrap_err().to_string();
    assert!(message.contains("uses @uri"), "{message}");
}

#[test]
fn tests_next_to_the_code_are_left_out() {
    let standard = r#"
intent = "i"
ban = ["old"]
[find.old]
languages = ["rust"]
query = '(call_expression function: (identifier) @f (#eq? @f "old")) @here'
rewrite = "new()"
"#;
    let source = "fn a() { old() }\n#[cfg(test)]\nmod tests {\n    fn b() { old() }\n}\n";
    let (text, moved) = rewritten(standard, "src/a.rs", source).unwrap();
    assert_eq!(moved, 1);
    assert!(text.contains("fn a() { new() }") && text.contains("fn b() { old() }"));
    let with_tests = format!("tests = true\n{standard}");
    assert_eq!(rewritten(&with_tests, "src/a.rs", source).unwrap().1, 2);
}

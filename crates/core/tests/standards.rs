use codling_core::{LIBRARY, Place, Settings, Standard, Standards};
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
        repo.write(&format!("standards/{name}.toml"), text);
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
                "react-component-in-component nested:2",
                "react-component-in-component nested:3",
                "react-fetch-in-effect fetch-in-effect:15",
                "react-many-effects many-effects:15",
                "react-many-states many-states:11",
                "react-raw-html raw-html:16",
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
            "typescript-double-cast double-cast:2",
            "typescript-silenced-error silenced:4",
            "typescript-silenced-error silenced:7",
        ]
    );
}

const OUTPUT: &str = r#"
job = "Writing output"
use = "logger"
why = "Output belongs in the log"
languages = ["python"]
files = ["*.py"]

[ways.logger]
how = "Use log.info"
query = '(call function: (attribute object: (identifier) @name (#eq? @name "log"))) @here'

[ways.print]
how = "print"
except = ["scripts/"]
query = '(call function: (identifier) @name (#eq? @name "print")) @here'
"#;

#[test]
fn every_way_is_counted_but_only_old_ones_count_against_it() {
    let repo = TestRepo::with_commit(&[
        ("standards/output.toml", OUTPUT),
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
        "standards/output.toml",
        &OUTPUT.replace("\"logger\"", "\"print\""),
    );
    assert_eq!(compare(), Some((1, 3)), "the other way is old now");
    repo.write(
        "standards/output.toml",
        &OUTPUT.replace("use = \"logger\"", ""),
    );
    assert_eq!(compare(), None, "nothing is old until someone decides");
}

#[test]
fn mistakes_in_a_standard_are_explained() {
    let unheld = "job = \"a\"\nwhy = \"b\"\nuse = \"c\"\n[ways.c]\nhow = \"d\"\n";
    for (text, expected) in [
        (
            OUTPUT.replace(
                "(identifier) @name (#eq? @name \"p",
                "(idontexist) @name (#eq? @name \"p",
            ),
            "standard x: way print: the query does not work for python",
        ),
        (OUTPUT.replace("@here", "@there"), "the query has no @here"),
        (
            OUTPUT.replace("use = \"logger\"", "use = \"loger\""),
            "`use` is loger, but the ways are logger, print",
        ),
        (
            OUTPUT.replace("[\"python\"]", "[]"),
            "at least one of `languages`",
        ),
        (unheld.into(), "nothing checks it"),
    ] {
        let message = Standard::parse("x", &text).unwrap_err().to_string();
        assert!(message.contains(expected), "{message}");
    }
    let held = format!("checked_by = \"clippy\"\n{unheld}");
    assert!(Standard::parse("x", &held).is_ok());
}

fn rewritten(standard: &str, path: &str, source: &str) -> Option<(String, usize)> {
    let repo = TestRepo::with_files(&[("standards/s.toml", standard), (path, source)]);
    let standards = Standards::read(repo.root()).unwrap();
    let settings = Settings::default();
    let mut files = standards.rewrite("s", repo.root(), &settings).unwrap();
    files.pop().map(|file| (file.text, file.moved))
}

const FETCH: &str = r#"
job = "Calling other services"
use = "client"
why = "w"
languages = ["typescript"]

[ways.client]
how = "h"

[ways.fetch]
how = "fetch()"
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
    let undecided = FETCH.replace("use = \"client\"", "");
    assert_eq!(rewritten(&undecided, "a.ts", source), None);
    let typo = FETCH.replace("(@url)", "(@uri)");
    let message = Standard::parse("s", &typo).unwrap_err().to_string();
    assert!(message.contains("uses @uri"), "{message}");
}

#[test]
fn tests_next_to_the_code_are_left_out() {
    let standard = r#"
job = "j"
use = "good"
why = "w"
languages = ["rust"]
[ways.good]
how = "h"
[ways.bad]
how = "h"
query = '(call_expression function: (identifier) @f (#eq? @f "old")) @here'
rewrite = "new()"
"#;
    let source = "fn a() { old() }\n#[cfg(test)]\nmod tests {\n    fn b() { old() }\n}\n";
    let (text, moved) = rewritten(standard, "src/a.rs", source).unwrap();
    assert_eq!(moved, 1);
    assert!(text.contains("fn a() { new() }") && text.contains("fn b() { old() }"));
    let with_tests = format!("include_tests = true\n{standard}");
    assert_eq!(rewritten(&with_tests, "src/a.rs", source).unwrap().1, 2);
}

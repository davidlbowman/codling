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

use codling_core::{Settings, Standard, StandardSettings, compare_rules};
use codling_testing::TestRepo;

fn follow(adapters: &[&str], rules: &[(&str, bool)]) -> Settings {
    Settings {
        standard: StandardSettings {
            adapters: adapters.iter().map(|a| a.to_string()).collect(),
            rules: rules.iter().map(|(id, on)| (id.to_string(), *on)).collect(),
        },
        ..Settings::default()
    }
}

/// `rule:line` for everything in one file that breaks a rule.
fn broken(repo: &TestRepo, settings: &Settings) -> Vec<String> {
    let standard = Standard::read(repo.root(), settings).unwrap();
    let violations = standard.check_disk(repo.root(), settings).unwrap();
    let show = |v: &codling_core::Violation| format!("{}:{}", v.rule, v.line);
    violations.iter().map(show).collect()
}

fn problem(repo: &TestRepo, settings: &Settings) -> String {
    Standard::read(repo.root(), settings)
        .unwrap_err()
        .to_string()
}

#[test]
fn react_rules_find_what_they_describe() {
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
        assert_eq!(
            broken(&repo, &follow(&["react"], &[])),
            [
                "react/component-in-component:2",
                "react/component-in-component:3",
                "react/fetch-in-effect:15",
                "react/many-effects:15",
                "react/many-states:11",
                "react/raw-html:16",
            ]
        );
    }
}

#[test]
fn typescript_rules_find_what_they_describe() {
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
    assert_eq!(
        broken(&repo, &follow(&["typescript"], &[])),
        [
            "typescript/any:1",
            "typescript/double-cast:2",
            "typescript/silenced-error:4",
            "typescript/silenced-error:7",
        ]
    );
}

#[test]
fn rules_can_be_turned_on_and_off_one_by_one() {
    let repo = TestRepo::with_files(&[("a.ts", "// @ts-ignore\nlet a: any;\n")]);
    assert_eq!(broken(&repo, &Settings::default()), [""; 0]);
    let off = follow(&["typescript"], &[("typescript/any", false)]);
    assert_eq!(broken(&repo, &off), ["typescript/silenced-error:1"]);
    let on = follow(&[], &[("typescript/any", true)]);
    assert_eq!(broken(&repo, &on), ["typescript/any:2"]);
}

const TEAM: &str = r#"
[[rules]]
name = "no-print"
why = "Output belongs in the log"
fix = "Use the logger"
languages = ["python"]
files = ["*.py"]
except = ["scripts/"]
query = '(call function: (identifier) @name (#eq? @name "print")) @here'
"#;

#[test]
fn teams_can_write_their_own_rules() {
    let repo = TestRepo::with_files(&[
        ("rules/team.toml", TEAM),
        ("a.py", "x = 1\nprint(x)\n# print(x)\n"),
        ("scripts/b.py", "print(1)\n"),
    ]);
    let settings = follow(&["rules/team.toml"], &[]);
    assert_eq!(broken(&repo, &settings), ["team/no-print:2"]);
}

#[test]
fn mistakes_in_a_standard_are_explained() {
    let repo = TestRepo::with_files(&[
        ("typo.toml", &TEAM.replace("identifier", "idontexist")),
        ("unmarked.toml", &TEAM.replace("@here", "@there")),
    ]);
    for (settings, expected) in [
        (follow(&["vue"], &[]), "use one of react, typescript"),
        (follow(&["gone.toml"], &[]), "adapter gone.toml"),
        (
            follow(&["react"], &[("react/x", true)]),
            "no rule called react/x",
        ),
        (
            follow(&["typo.toml"], &[]),
            "typo/no-print: the query does not work for python",
        ),
        (follow(&["unmarked.toml"], &[]), "the query has no @here"),
    ] {
        let message = problem(&repo, &settings);
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn moving_code_does_not_break_rules_again() {
    let repo = TestRepo::with_commit(&[("a.ts", "let a: any;\nlet b: any;\n")]);
    let settings = follow(&["typescript"], &[]);
    let standard = Standard::read(repo.root(), &settings).unwrap();
    let before = standard
        .check_commit(repo.root(), "HEAD", &settings)
        .unwrap();
    assert_eq!(before.len(), 2);
    repo.rename("a.ts", "b.ts");
    let moved = standard.check_disk(repo.root(), &settings).unwrap();
    assert_eq!(compare_rules(&before, &moved), []);
    repo.write("c.ts", "let c: any;\n");
    let more = standard.check_disk(repo.root(), &settings).unwrap();
    let changes = compare_rules(&before, &more);
    assert_eq!((changes[0].before, changes[0].after), (2, 3));
}

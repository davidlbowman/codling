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

/// Lines that some standard of a group finds, against those that end with `//~`.
fn assert_finds_marked_lines(group: &str, name: &str, source: &str) {
    let repo = TestRepo::with_files(&[(name, source)]);
    add_from_library(&repo, group);
    let standards = Standards::read(repo.root()).unwrap();
    let places = standards.places(repo.root(), &Settings::default()).unwrap();
    let lines = source.lines().enumerate();
    let marked = lines.filter(|(_, l)| l.contains("//~") || l.contains("/*~*/"));
    let marked: Vec<usize> = marked.map(|(at, _)| at + 1).collect();
    let mut found: Vec<usize> = places.iter().map(|p| p.line).collect();
    found.sort_unstable();
    assert_eq!(found, marked, "{places:?}");
}

#[test]
fn components_inside_components_are_found() {
    let source = r#"
import { memo as remember, createElement } from "react";
const createDialog = () => { const Dialog = () => <b />; return Dialog; };
const withX = (C) => { const W = (p) => <C {...p} />; return W; };
const Page = remember(function Page({ a }) {
  const Row = () => a && <i />; //~
  function Cell() { return <i />; } //~
  class Panel extends Component { render() { return <b />; } } //~
  const Plain = () => createElement("div"); //~
  const Box = styled.div`color: red`; //~
  const Same = remember(Other); //~
  const Guarded = withX(Other); //~
  const Icon = a ? Sun : Moon;
  const Title = <h1 />;
  const Handler = () => save();
  const renderRow = () => <i />;
  return <Table renderCell={() => <i />} components={{
    Td: CustomTd,
    Tr: (p) => <tr {...p} />, //~
  }} />;
});
class Screen extends Component {
  render() { return <List ListEmptyComponent={() => <b />} header={<b />} />; } //~
}
"#;
    for name in ["app.tsx", "app.jsx"] {
        assert_finds_marked_lines("react-component", name, source);
    }
}

#[test]
fn loading_in_effects_is_found() {
    let source = r#"
import http from "axios";
import { useEffect as run } from "react";
import { listTeams, saveDraft } from "./api";
const client = http.create({});
function App({ id }) {
  const [teams, setTeams] = useState([]);
  const refresh = useCallback(async () => { setTeams(await listTeams(id)); }, [id]);
  React.useEffect(() => { const load = async () => { await fetch("/x"); }; load(); }); //~
  run(() => { http.get(`/x/${id}`).then(log); }, [id]); //~
  useEffect(() => { client.get("/x").then(log); }, []); //~
  useEffect(() => { listTeams(id).then((all) => setTeams(all)); }, [id]); //~
  useEffect(() => { refresh(); }, [refresh]); //~
  useEffect(() => { fetch("/log", { method: "POST" }); }, []);
  useEffect(() => { document.fonts.load("1em X").then(() => setTeams([])); }, []);
  useEffect(() => { saveDraft(teams).then(() => setTeams([])); }, [teams]);
  return <button onClick={async () => setTeams(await listTeams(id))} />;
}
"#;
    assert_finds_marked_lines("react-fetch", "app.tsx", source);
}

#[test]
fn effects_that_trigger_each_other_are_found() {
    let source = r#"
function useThing(id) {
  const [a, setA] = useState(0);
  const [b, setB] = useState(0);
  const [state, dispatch] = useReducer(reduce, {});
  const reset = () => setB(0);
  useEffect(() => { setTimeout(setA, 100, id); }, [id]);
  React.useEffect(() => { reset(); }, [a]); //~
  useEffect(() => { log(b); }, [b]); //~
  useEffect(() => { dispatch({ type: "x" }); }, [id]);
  useEffect(() => { document.title = state.title; }, [state.title]); //~
  useEffect(() => { log(id); }, [id]);
}
function useCounter() {
  const [n, setN] = useState(0);
  useEffect(() => { setN(n + 1); }, [n]);
}
"#;
    assert_finds_marked_lines("react-many-effects", "thing.ts", source);
}

#[test]
fn states_that_change_together_are_found() {
    let source = r#"
import { useState as useLocal } from "react";
function App() {
  const [open, setOpen] = useLocal(false);
  const [data, setData] = useLocal(null);
  const [busy, setBusy] = useLocal(false); //~
  const [x, setX] = React.useState(0);
  const [y, setY] = React.useState(0); //~
  const load = async () => { setBusy(true); try { setData(await get()); } finally { done(); } };
  const move = (e) => (setX(e.x), setY(e.y));
  const toggle = () => { setOpen(!open); };
}
"#;
    assert_finds_marked_lines("react-many-states", "app.tsx", source);
}

#[test]
fn unsafe_html_is_found() {
    let source = r#"
import { FOOTER } from "./texts";
const INTRO = "<b>hi</b>";
const css = `body { color: red }`;
function App({ html, name }) {
  const clean = useMemo(() => DOMPurify.sanitize(html), [html]);
  const raw = { __html: html };
  let text = "";
  box.innerHTML = "";
  box.innerHTML = `<b>${escapeHtml(name)}</b>`;
  box.innerHTML = text; //~
  box.innerHTML += "<b>" + name + "</b>"; //~
  box?.insertAdjacentHTML("beforeend", `<b>${name}</b>`); //~
  document.write(html); //~
  file.write(html);
  copy(box.innerHTML);
  new Function("return this")();
  new Function("a", `return ${name}`); //~
  createElement("p", { dangerouslySetInnerHTML: raw }); //~
  return <>
    <p dangerouslySetInnerHTML={{ __html: clean }} />
    <p dangerouslySetInnerHTML={{ __html: INTRO + FOOTER }} />
    <style dangerouslySetInnerHTML={{ __html: css }} />
    <p dangerouslySetInnerHTML={{ __html: unescape(html) }} />{/*~*/}
    <iframe sandbox="" srcDoc={html} />
    <iframe srcDoc={html} />{/*~*/}
  </>;
}
"#;
    for name in ["app.tsx", "app.jsx"] {
        assert_finds_marked_lines("react-raw-html", name, source);
    }
}

#[test]
fn values_nobody_checked_are_found() {
    let source = r#"
let a: any = 1; //~
const schema = z.object({ a: z.any() }); //~
let b = "any";
const c: Config = JSON.parse(text);
const { name } = JSON.parse(text); //~
async function f(response: Response) {
  const body = await response.json(); //~
  const typed = await response.json<Body>();
  const known = JSON.parse(text);
  if (isBody(known)) return known.id;
  return body.id + typed.id;
}
"#;
    assert_finds_marked_lines("typescript-any", "a.ts", source);
}

#[test]
fn casts_to_anything_are_found() {
    let source = r#"
type Whatever = unknown;
let a = b as unknown as string; //~
let c = a as unknown;
let d = (a as any) as string; //~
let e = a as never as string[]; //~
let f = <Shop>(<unknown>a); //~
let g = a as Whatever as Shop; //~
let h = ["x"] as const;
function find<T>(value: unknown): T { return value as T; } //~
function shop(id: string) {
  const found: unknown = shops.get(id);
  const other: unknown = shops.get(id);
  if (isShop(other)) return other as Shop;
  return found as Shop; //~
}
"#;
    assert_finds_marked_lines("typescript-double-cast", "a.ts", source);
    let below = "let a = {\n  b: 1,\n} as unknown as C; //~\n";
    assert_finds_marked_lines("typescript-double-cast", "a.tsx", below);
}

#[test]
fn hidden_type_errors_are_found() {
    let source = "// @ts-ignore
let a: Many = \"@ts-ignore\";
// Do not use @ts-ignore here
/* @ts-nocheck */
/** @ts-ignore: it is fine */
// @ts-expect-error it is fine
let b;
// @ts-expect-error
let c;
";
    let repo = TestRepo::with_files(&[("a.ts", source), ("a.test.ts", source)]);
    assert_eq!(found(&repo), [""; 0], "there are no standards yet");
    add_from_library(&repo, "typescript-silenced-error");
    assert_eq!(
        found(&repo),
        [
            "typescript-silenced-error ts-expect-error-without-reason:8",
            "typescript-silenced-error ts-ignore:1",
            "typescript-silenced-error ts-ignore:4",
            "typescript-silenced-error ts-ignore:5",
        ]
    );
    let above = "// The library has no types.\n// @ts-expect-error\nlet a;\n";
    assert_finds_marked_lines("typescript-silenced-error", "a.ts", above);
}

#[test]
fn queries_can_agree_on_names() {
    let standard = r#"
intent = "i"
ban = ["reopened"]

[find.reopened]
languages = ["typescript"]
query = '(call_expression function: (_) @f (#eq? @f "open") arguments: (arguments (identifier) @same.file)) @here'
inside = '(statement_block) @here @block'
contains.block = '(call_expression function: (_) @f (#eq? @f "close") arguments: (arguments (identifier) @same.file))'
unless.block = '(call_expression function: (_) @f (#eq? @f "flush") arguments: (arguments (identifier) @same.file))'
"#;
    let source = "{ open(a); close(b); }\n{ open(a); close(a); }\n{ open(a); close(a); flush(a); }\n\
                  { open(a); close(a); flush(b); }\n";
    let repo = TestRepo::with_files(&[("codling/s.toml", standard), ("a.ts", source)]);
    assert_eq!(found(&repo), ["s reopened:2", "s reopened:4"]);
    let typo = standard.replace("contains.block", "contains.blok");
    let message = Standard::parse("s", &typo).unwrap_err().to_string();
    assert!(
        message.contains("nothing is captured as @blok"),
        "{message}"
    );
}

#[test]
fn rust_standards_find_what_they_describe() {
    let source = "fn z() { rusqlite::Connection::open(x); }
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
            "rust-database rusqlite::Connection::open:1",
            "rust-http reqwest::get:2",
            "rust-string-errors result-with-text:2",
            "rust-clock std::time::Instant::now:3",
            "rust-unwrap unwrap:4",
            "rust-explained-exceptions silenced:5",
            "rust-random rand::random:5",
            "rust-silenced-warnings allow:5",
            "rust-environment std::env::var:6",
            "rust-explained-exceptions silenced:6",
            "rust-files std::fs::read:6",
            "rust-exit std::process::exit:7",
            "rust-processes std::process::Command::new:7",
            "rust-printing std::dbg!:8",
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

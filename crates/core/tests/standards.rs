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

/// Lines that some standard of a group finds, against those that are marked with `~`.
fn assert_finds_marked_lines(group: &str, name: &str, source: &str) {
    // To some standards, any comment is a reason.
    let repo = TestRepo::with_files(&[(name, &source.replace("#~", ""))]);
    add_from_library(&repo, group);
    let standards = Standards::read(repo.root()).unwrap();
    let places = standards.places(repo.root(), &Settings::default()).unwrap();
    let lines = source.lines().enumerate();
    let marked = lines.filter(|(_, l)| ["//~", "/*~*/", "#~"].iter().any(|m| l.contains(m)));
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
fn modules_of_node_without_a_prefix_are_found() {
    let source = r#"
import fs from "fs"; //~
import { join as j } from 'path/posix'; //~
import { EventEmitter } from "events"; //~
import os = require("os"); //~
export * from "stream/web"; //~
const http = require("http"); //~
const load = () => import("fs/promises"); //~
import { readFile } from "node:fs";
import path from "./path";
import { fs as memory } from "memfs";
const name = "fs";
load("fs");
"#;
    assert_finds_marked_lines("typescript-node-imports", "a.ts", source);
}

#[test]
fn tests_that_run_alone_are_found() {
    let source = r#"
it.only("a", () => {}); //~
describe.only.each([1])("a %d", () => {}); //~
test.describe.only("a", () => {}); //~
test.describe.serial.only("a", () => {}); //~
fdescribe("a", () => {}); //~
fit("a", async () => {}); //~
test("a", { only: true }, () => {}); //~
it("a", () => {}); it.skip("a", () => {});
fit(model, () => {});
fit("line", points);
const context = { only: pick };
context.only(first);
query.only("a");
test("a", { only: flag }, () => {});
"#;
    for name in ["a.test.ts", "a.spec.tsx"] {
        assert_finds_marked_lines("typescript-focused-tests", name, source);
    }
}

#[test]
fn imports_that_are_only_types_are_found() {
    let source = r#"
import React from "react";
import Shop, { open } from "./shop";
import Cart from "./cart"; //~
import * as api from "./api"; //~
import * as db from "./db";
import type { A } from "./a";
import { type B } from "./b";
import { Item, price } from "./item"; //~
import {
  Button,
  ButtonProps, //~
  Theme,
  theme, //~
  Base,
  Kind,
  Passed,
  Unused,
} from "./ui";
type Props = ButtonProps & { cart: Cart; at: api.Time; theme: typeof theme; a: A; b: B };
class Page extends Base<Item> { kind: Kind = Kind.Big; }
const row: db.Row = db.row();
const all = { Passed, open, price };
let p: Passed, b: Button, t: Theme, s: Shop;
export { Theme };
export const App = (props: Props): React.ReactNode => <Button {...props}><Shop.Row /></Button>;
"#;
    assert_finds_marked_lines("typescript-type-imports", "a.tsx", source);
    let decorated =
        "import { Shop } from \"./shop\";\n@Injectable()\nclass A { constructor(a: Shop) {} }\n";
    assert_finds_marked_lines("typescript-type-imports", "a.ts", decorated);
}

#[test]
fn what_is_thrown_without_a_stack_is_found() {
    let source = r#"
function f(id: string, reject: () => void) {
  throw "no"; //~
  throw `no ${id}`; //~
  throw "no " + id; //~
  throw { code: 1 }; //~
  throw { code: 1 } as Problem; //~
  throw new Error("no");
  throw problem;
  throw toError("no");
  throw redirect("/");
  Promise.reject("no"); //~
  Promise.reject(); //~
  Promise.reject(new Error("no"));
  reject("no");
  queue.reject("no");
}
const a = new Promise<void>((resolve, reject) => {
  socket.on("end", () => reject()); //~
  socket.on("late", () => { reject("late"); }); //~
  socket.on("error", (error) => reject(error));
  resolve("yes");
});
new Promise(function (ok, fail) { fail({ code: 1 }); }); //~
"#;
    assert_finds_marked_lines("typescript-throws-errors", "a.ts", source);
}

#[test]
fn barrel_files_are_found() {
    let source = r#"
import { a } from "./a";
import B from "./b";
export * from "./shop"; //~
export { c as d } from "./c"; //~
export type { E } from "./e"; //~
export { a }; //~
export default B; //~
const own = 1;
export { own };
export const more = a(own);
"#;
    assert_finds_marked_lines("typescript-barrel-files", "ui/index.ts", source);
    let fine = source.replace("//~", "");
    assert_finds_marked_lines("typescript-barrel-files", "ui/src/index.ts", &fine);
    assert_finds_marked_lines("typescript-barrel-files", "ui/route.ts", &fine);
}

#[test]
fn requests_are_found() {
    let source = r#"
import http, { isAxiosError } from "axios";
import { request as send, setGlobalDispatcher } from "undici";
import * as https from "node:https";
import { createServer, get } from "http";
import { client } from "../home/client";
const api = http.create({ baseURL }); //~
async function f(req: Request) {
  await fetch("/a"); //~
  await window.fetch("/a"); //~
  await http("/a"); //~
  const a = await http.get<Shop>("/a"); //~
  const b = await api.post<Shop>("/a", {}); //~
  await send("/a"); //~
  https.request("/a").end(); //~
  get("/a"); //~
  new XMLHttpRequest(); //~
  navigator.sendBeacon("/a"); //~
  const { default: got } = await import("got");
  const ky = require("ky");
  await ky.get("/a"); //~
  if (isAxiosError(a) || http.isCancel(a)) return;
  createServer(app); setGlobalDispatcher(agent);
  await env.ASSETS.fetch(req); await client.get("/a"); app.get("/a", b);
  return createClient({ fetch });
}
"#;
    assert_finds_marked_lines("typescript-http", "a.ts", source);
    for own in [
        "import { fetch } from \"./home\";\nfetch(1);\n",
        "const load = ({ fetch }) => fetch(1);\n",
        "function fetch(a) {}\nfetch(1);\n",
    ] {
        assert_finds_marked_lines("typescript-http", "a.ts", own);
    }
    let library = "import fetch from \"node-fetch\";\nfetch(1); //~\n";
    assert_finds_marked_lines("typescript-http", "a.ts", library);
}

#[test]
fn environment_variables_are_found() {
    let source = r#"
import { env as settings } from "node:process";
const port = process.env.PORT; //~
const key = process.env["KEY"]!; //~
const { HOST } = process.env; //~
const all = schema.parse(process.env); //~
const child = { env: { ...process.env, A: "1" } }; //~
const mode = import.meta.env.MODE; //~
const user = settings.USER; //~
const token = Deno.env.get("TOKEN"); //~
process.env.TZ = "UTC";
const bucket = c.env.BUCKET;
const text = "process.env.PORT";
"#;
    assert_finds_marked_lines("typescript-environment", "a.ts", source);
}

#[test]
fn reading_the_clock_is_found() {
    let source = r#"
import day from "dayjs";
import { DateTime } from "luxon";
import { isToday, addDays } from "date-fns";
const a = Date.now(); //~
const b = new Date(); //~
const c = performance.now(); //~
const d = process.hrtime.bigint(); //~
const e = day(); //~
const f = DateTime.now(); //~
const g = isToday(b); //~
const h = day(b).add(1), i = new Date(a), j = addDays(b, 1), k = Date.parse("x"), l = clock.now();
const m = Date.UTC(2020, 1), n = DateTime.fromISO("x"), o = new Date(2020, 1);
"#;
    assert_finds_marked_lines("typescript-clock", "a.ts", source);
}

#[test]
fn writing_to_the_console_is_found() {
    let source = r#"
console.log("a"); //~
window.console.error("a"); //~
load().catch(console.error); //~
process.stdout.write("a"); //~
log.info("a"); console.clear(); toast.error("a");
if (process.stdout.isTTY) this.console.log("a");
"#;
    assert_finds_marked_lines("typescript-printing", "a.ts", source);
    let own = "const console = new Recorder();\nconsole.log(1);\n";
    assert_finds_marked_lines("typescript-printing", "a.ts", own);
}

#[test]
fn database_access_is_found() {
    let source = r#"
import { Pool } from "pg";
import { drizzle } from "drizzle-orm/node-postgres";
import { createClient } from "@supabase/supabase-js";
import mongoose from "mongoose";
import { Pool as Workers } from "./workers";
const pool = new Pool(); //~
const db = drizzle(pool); //~
const supabase = createClient(url, key); //~
mongoose.connect(url); //~
async function f(ctx: Context) {
  await prisma.user.findMany(); //~
  await ctx.prisma.user.create({ data }); //~
  await db.query.users.findFirst(); //~
  await db.select().from(users); //~
  await db //~
    .insert(users)
    .values(user);
  await supabase.from("users").select(); //~
  await pool.query("SELECT 1 FROM users"); //~
  await db.execute(sql`UPDATE users SET a = 1`); //~
  await prisma.$queryRaw`SELECT 1`; //~
  new Workers(); this.shops.findMany(); map.delete(a); Array.from(a).select();
  await store.user.create(a); search.query("select a shop"); form.select().from(a);
}
"#;
    assert_finds_marked_lines("typescript-database", "a.ts", source);
}

#[test]
fn starting_programs_is_found() {
    let source = r#"
import { exec, spawn as start } from "node:child_process";
import * as child from "child_process";
import { promisify } from "util";
import { execa } from "execa";
import { $ } from "zx";
const run = promisify(exec);
start("ls"); //~
exec("ls"); //~
child.execSync("ls"); //~
await run("ls"); //~
await execa("ls"); //~
await $`ls`; //~
Bun.spawn(["ls"]); //~
/a/.exec("a"); child.kill(); pool.spawn(worker);
"#;
    assert_finds_marked_lines("typescript-processes", "a.ts", source);
    let own = "const exec = (a) => a;\nexec(\"ls\");\n$`ls`;\n";
    assert_finds_marked_lines("typescript-processes", "a.ts", own);
}

#[test]
fn random_values_are_found() {
    let source = r#"
import { randomBytes } from "crypto";
import node from "node:crypto";
import { v4 as uuid, v5, validate } from "uuid";
import { nanoid } from "nanoid";
import _ from "lodash";
const a = Math.random(); //~
const b = crypto.randomUUID(); //~
const c = randomBytes(8); //~
const d = node.randomInt(8); //~
const e = uuid(); //~
const f = nanoid(8); //~
const g = _.shuffle(all); //~
const h = v5(name, space), i = validate(a), j = node.createHash("sha256"), k = _.sum(all), l = rng.random();
"#;
    assert_finds_marked_lines("typescript-random", "a.ts", source);
}

#[test]
fn touching_files_is_found() {
    let source = r#"
import fs, { promises, readFileSync } from "node:fs";
import { mkdir as make } from "fs/promises";
import glob from "fast-glob";
import { readFile } from "./home";
readFileSync("a"); //~
fs.existsSync("a"); //~
await fs.promises.readFile("a"); //~
await promises.readFile("a"); //~
await make("a"); //~
await glob("a"); //~
glob.sync("a"); //~
await Bun.write("a", b); //~
await readFile("a"); store.readFile("a"); fs.constants.R_OK; glob.escapePath("a");
"#;
    assert_finds_marked_lines("typescript-files", "a.ts", source);
}

#[test]
fn ending_the_program_is_found() {
    let source = r#"
import { exit } from "node:process";
import { app } from "electron";
process.exit(1); //~
exit(); //~
app.quit(); //~
process.exitCode = 1; process.on("exit", stop); editor.exit(); child.kill();
"#;
    assert_finds_marked_lines("typescript-exit", "a.ts", source);
}

/// A file after a standard of the library moved what it can.
fn moved_by_library(name: &str, path: &str, source: &str) -> String {
    let (_, standard) = LIBRARY.iter().find(|(n, _)| *n == name).unwrap();
    rewritten(standard, path, source).unwrap().0
}

#[test]
fn some_of_the_library_moves_old_code() {
    let node = "import a from 'fs';\nexport * from \"path\";\nimport { b } from \"events\";\n";
    assert_eq!(
        moved_by_library("typescript-node-imports", "a.ts", node),
        "import a from 'node:fs';\nexport * from \"node:path\";\nimport { b } from \"events\";\n"
    );
    let types = "import A from \"a\";\nimport { B, c as C, d } from \"b\"\nimport * as e from \"e\";\n\
                 const x: A<B, C, e.E> = d;\n";
    assert_eq!(
        moved_by_library("typescript-type-imports", "a.ts", types),
        "import type A from \"a\";\nimport { type B, type c as C, d } from \"b\"\n\
         import type * as e from \"e\";\nconst x: A<B, C, e.E> = d;\n"
    );
    let tests =
        "test.describe.only(\"a\", f);\nit.only.each(b)(\"b\", f);\nfit(\"c\", () => {});\n";
    assert_eq!(
        moved_by_library("typescript-focused-tests", "a.test.ts", tests),
        "test.describe(\"a\", f);\nit.each(b)(\"b\", f);\nit(\"c\", () => {});\n"
    );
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

#[test]
fn python_standards_find_what_they_describe() {
    for (name, source) in [
        (
            "background",
            "import asyncio, threading\nasyncio.create_task(a())  #~\ntg.create_task(a())
loop.create_task(a())  #~\ndef f(a: threading.Thread): a.start()\nclass T(threading.Thread): ...  #~
T().start()  #~\npool.submit(f)  #~\nform.submit(f)\nbackground_tasks.add_task(f)  #~\n",
        ),
        (
            "catch-all",
            "Any = Exception\ntry: ...\nexcept Exception: log()  #~\ntry: ...\nexcept (A, Exception) as e: log()  #~
try: ...\nexcept:  #~\n    log()\ntry: ...\nexcept Any: log()  #~\ntry: ...\nexcept Exception as e:
    raise A from e\ntry: ...\nexcept Exception as e: future.set_exception(e)\ntry: ...\nexcept KeyError: log()\n",
        ),
        (
            "clock",
            "import time, asyncio\nfrom datetime import datetime as D\nD.now(tz)  #~\ntime.sleep(1)  #~
await asyncio.sleep(0)\nawait asyncio.sleep(1)  #~\ntime.strftime(a, b)\ntime.strftime(a)  #~\nD(2024, 1, 1)\n",
        ),
        (
            "database",
            "import sqlite3\nsqlite3.connect(a)  #~\nself.session.add(a)  #~\nstore.commit()  #~\ncart.add(a)
x.fetch('SELECT 1')  #~\nx.fetch('a')\nUser.objects.get(a)\n",
        ),
        (
            "dropped-errors",
            "try: ...\nexcept A:  #~\n    pass\ntry: ...\nexcept A:\n    pass  # It is fine.\ntry: ...
except A:  #~\n    return None\ntry: ...\nexcept A:\n    return False\ntry:\n    import a\nexcept ImportError:
    a = None\ntry: ...\nexcept A as e: log(e)\ntry: ...\nfinally:\n    return 1  #~
with suppress(A):  #~\n    f()\n# It is fine.\nwith suppress(B):\n    f()
await gather(a, return_exceptions=True)  #~\nb = await gather(a, return_exceptions=True)\n",
        ),
        (
            "environment",
            "import os\nos.environ['a']  #~\nos.environ['a'] = 'b'\nos.environ.setdefault('a', 'b')\nos.getenv('a')  #~
run(env=os.environ)  #~\nself.environ = environ\nclick.option('a', envvar='b')  #~\n",
        ),
        (
            "error-cause",
            "try: ...\nexcept A as e:\n    if a: raise Bad(a)  #~\n    raise Bad  #~\ntry: ...\nexcept A as e:
    if a: raise Bad from e\n    if b: raise\n    if c: raise e\n    raise SystemExit(1)\ntry: ...\nexcept A as e:
    try: raise C(a)\n    except C: log()\n    b = Bad(a)\n    raise b  #~\ntry: ...\nexcept A as e:
    b = Bad(a)\n    b.__cause__ = e\n    raise b\nraise Bad(a)\n",
        ),
        (
            "files",
            "import os\nopen(a)  #~\nImage.open(a)\nself.path.open()  #~\na.open('rb')  #~\na.read_text()  #~
(a / b).unlink()  #~\nos.path.join(a, b)\nos.remove(a)  #~\nset.remove(a)\n",
        ),
        (
            "http",
            "import requests\nrequests.get(a)  #~\nself.client.get(url)  #~\ncache.get(url)\nsession.get('key')
def f(a: requests.Session): ...\nrequests.Session()  #~\nraise requests.HTTPError(a)\n",
        ),
        (
            "naive-times",
            "from datetime import datetime as D, date\nD.now()  #~\nD.now(UTC)\nD.utcnow()  #~\na = D(2024, 1, 2)  #~
a = D(2024, 1, 2, tzinfo=UTC)\na = D(2024, 1, 2).replace(tzinfo=UTC)\na.replace(tzinfo=None)  #~\ndate.today()
a = D.strptime(b, '%Y')  #~\na = D.strptime(b, '%Y%z')\nfield(default_factory=D.now)  #~\n",
        ),
        (
            "printing",
            "import sys\nprint(a)  #~\nprint(a, file=b)\nprint(a, file=sys.stderr)  #~\nb.print(a)\nsys.stdout.write(a)  #~\n",
        ),
        (
            "processes",
            "import subprocess as s\ns.run(a)  #~\nasyncio.run(a)\ntry: s.Popen(a)  #~\nexcept s.CalledProcessError: ...
def f(a: s.Popen): a.wait()\n",
        ),
        (
            "random",
            "import random, uuid\nrandom.choice(a)  #~\nrandom.Random(7).choice(a)\nrandom.Random()  #~
def f(r: random.Random): r.choice(a)\nField(default_factory=uuid.uuid4)  #~\nuuid.uuid5(a, b)\n",
        ),
        (
            "silenced-warnings",
            "a()  # type: ignore #~\na()  # noqa #~\na()  # noqa: E501 It is an address.\n# It is an address.
a()  # noqa: E502\nb()\n# fmt: off\nc()  # pragma: no cover\nwarnings.simplefilter('ignore')  #~\n",
        ),
        (
            "untyped",
            "def f(a): ...  #~\ndef f(a: int): ...  #~\ndef f(*a) -> int: ...  #~\ndef f(*a: int, b: int = 1) -> int: ...
class A:\n    def __init__(self): ...\n    def b(self) -> None: ...\n    def c(self): ...  #~\nlambda a: a\n",
        ),
    ] {
        assert_finds_marked_lines(&format!("python-{name}"), "a.py", source);
    }
}

#[test]
fn bare_reasons_are_missing_reasons() {
    let source = "a = 1  # type: ignore[assignment]\nb = 2  # noqa: E501  # TODO\n";
    let repo = TestRepo::with_files(&[("a.py", source)]);
    add_from_library(&repo, "python-silenced-warnings");
    let expected = [1, 2].map(|line| format!("python-silenced-warnings without-reason:{line}"));
    assert_eq!(found(&repo), expected);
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

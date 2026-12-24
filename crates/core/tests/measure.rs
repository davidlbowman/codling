use codling_core::{Language, measure};

/// (name, line, lines, complexity, nesting)
type Row = (&'static str, usize, usize, u32, u32);

fn check(language: Language, source: &str, expected: &[Row]) {
    let file = measure("test".into(), language, source.as_bytes());
    assert!(!file.syntax_errors, "the test source should parse cleanly");
    let actual: Vec<_> = file
        .functions
        .iter()
        .map(|f| (f.name.as_str(), f.line, f.lines, f.complexity, f.nesting))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn rust() {
    let source = r#"
impl<T> Stack<T> {
    fn simple(&self) -> u8 { 1 }
    fn busy(&self, a: bool, b: bool) {
        if a && b {
            for x in 0..3 {
                match x { 0 => (), _ => () }
            }
        } else if a {
            let f = || if b { 1 } else { 2 };
        } else {
        }
    }
}
trait T { fn no_body(&self); }
"#;
    // busy: 1 + if + && + for + 2 arms + else if + if in closure
    check(
        Language::Rust,
        source,
        &[("Stack.simple", 3, 1, 1, 0), ("Stack.busy", 4, 10, 8, 3)],
    );
}

#[test]
fn python() {
    let source = r#"
class Cart:
    def total(self, items):
        try:
            for i in items:
                if i and i.ok or i.free:
                    pass
                elif i.bad:
                    pass
        except ValueError:
            return [x for x in items if x]
        def inner():
            return 1 if items else 2
"#;
    // total: 1 + for + if + and + or + elif + except + comprehension for + if
    check(
        Language::Python,
        source,
        &[("Cart.total", 3, 11, 9, 3), ("Cart.inner", 12, 2, 2, 0)],
    );
}

#[test]
fn go() {
    let source = r#"package main
func (s *Server[T]) Handle(a int) {
	if a > 1 || a < 0 {
	} else if a == 1 {
		switch a {
		case 1:
		default:
		}
	}
}
func plain() { go func() { for { } }() }
"#;
    check(
        Language::Go,
        source,
        &[("Server.Handle", 2, 9, 5, 2), ("plain", 11, 1, 2, 1)],
    );
}

#[test]
fn typescript() {
    let source = r#"
class Api {
  load = async (id?: string): Promise<void> => {
    while (id) { if (id) { break } else if (!id) { continue } }
  }
  get(x: number) { return x ? 1 : x ?? 2 }
}
const short = (a: number) => a && 1;
export const run = function () { try { } catch { } };
list.forEach(() => { });
const chat = Effect.gen(function* () { list.map(() => { }); });
(() => { })();
"#;
    check(
        Language::TypeScript,
        source,
        &[
            ("Api.load", 3, 3, 4, 2),
            ("Api.get", 6, 1, 3, 0),
            ("run", 9, 1, 2, 1),
            ("list.forEach callback", 10, 1, 1, 0),
            ("chat", 11, 1, 1, 0),
            ("list.map callback", 11, 1, 1, 0),
            ("<anonymous>", 12, 1, 1, 0),
        ],
    );
}

#[test]
fn jsx_and_tsx() {
    let jsx = "function App({ on }) { return on && <p>hi</p>; }";
    check(Language::JavaScript, jsx, &[("App", 1, 1, 2, 0)]);
    let tsx = "const App = (p: { on: boolean }) => { return <p>{p.on ? 1 : 2}</p>; };";
    check(Language::Tsx, tsx, &[("App", 1, 1, 2, 0)]);
}

#[test]
fn deep_nesting_does_not_overflow() {
    let source = format!("x = {}1{}", "(".repeat(50_000), ")".repeat(50_000));
    measure("deep.js".into(), Language::JavaScript, source.as_bytes());
}

#[test]
fn broken_and_binary_input_is_flagged_not_fatal() {
    let file = measure("x".into(), Language::Rust, b"fn ok() {}\nfn ((( \xff\x00");
    assert!(file.syntax_errors);
    measure("x".into(), Language::Python, &[]);
}

#[test]
fn lines_of_nested_functions_belong_to_them() {
    let source = "const make = () => {\n  const a = 1;\n  function inner() {\n    a;\n    a;\n  }\n  return inner;\n};";
    let file = measure("x".into(), Language::JavaScript, source.as_bytes());
    let own: Vec<_> = file
        .functions
        .iter()
        .map(|f| (f.lines, f.own_lines))
        .collect();
    assert_eq!(own, [(8, 5), (4, 4)]);
}

use codling_core::{Language, Limits, measure};
use codling_testing::tangled;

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
    let source = r"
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
";
    // busy: 1 + if + && + for + 2 arms + else if + if in closure
    check(
        Language::Rust,
        source,
        &[("Stack.simple", 3, 1, 1, 0), ("Stack.busy", 4, 10, 8, 3)],
    );
}

#[test]
fn python() {
    let source = r"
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
";
    // total: 1 + for + if + and + or + elif + except + comprehension for + if
    check(
        Language::Python,
        source,
        &[("Cart.total", 3, 11, 9, 3), ("Cart.inner", 12, 2, 2, 0)],
    );
}

#[test]
fn go() {
    let source = r"package main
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
";
    check(
        Language::Go,
        source,
        &[("Server.Handle", 2, 9, 5, 2), ("plain", 11, 1, 2, 1)],
    );
}

#[test]
fn typescript() {
    let source = r"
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
";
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
    assert_eq!(own, [(8, 4), (4, 4)]);
}

#[test]
fn comments_blank_lines_and_docstrings_are_not_code() {
    let own = |language, source: &str| {
        let file = measure("x".into(), language, source.as_bytes());
        file.functions[0].own_lines
    };
    let rust =
        "fn a() {\n    /// Doc\n    /* one\n    two */\n\n    b(); // why\n    c(\"x\n    y\");\n}";
    assert_eq!(own(Language::Rust, rust), 5);
    let python =
        "def a():\n    \"\"\"What\n\n    it does.\"\"\"\n    # why\n    return '''x\n    y'''\n";
    assert_eq!(own(Language::Python, python), 3);
}

#[test]
fn cognitive_complexity_grows_with_nesting() {
    let cognitive = |language, source: &str| {
        let file = measure("x".into(), language, source.as_bytes());
        file.functions[0].cognitive
    };
    // A switch costs 1 however many cases it has.
    let flat =
        "function a(n) { switch (n) { case 1: return 1; case 2: return 2; default: return 0; } }";
    assert_eq!(cognitive(Language::JavaScript, flat), 1);
    // if 1, && 1, || 1, for 2, if 3, else if 1, else 1
    let deep = "function a(b, c, d) { if (b && c && d || b) { for (;;) { if (b) {} else if (c) {} else {} } } }";
    assert_eq!(cognitive(Language::JavaScript, deep), 10);
    // The error handler costs 1, not the try. Inside it, if 2.
    let python =
        "def a():\n    try:\n        b()\n    except E:\n        if c:\n            pass\n";
    assert_eq!(cognitive(Language::Python, python), 3);
    let go = "func a(x int) { if x > 1 { b() } else if x > 0 { c() } else { d() } }";
    assert_eq!(cognitive(Language::Go, go), 3);
    let rust = "fn a(x: u8) { if x > 1 { b() } else if x > 0 { c() } else { d() } }";
    assert_eq!(cognitive(Language::Rust, rust), 3);
}

#[test]
fn long_but_simple_functions_are_not_debt() {
    let debt = |branches, steps| {
        let source = tangled("a", branches) + &"    step()\n".repeat(steps);
        let file = measure("a.py".into(), Language::Python, source.as_bytes());
        Limits::default().tangled_debt(&file.functions[0])
    };
    assert_eq!(debt(2, 200), 0);
    assert!(debt(8, 200) > 0);
}

#[test]
fn csharp() {
    let source = r"
public class Shop : IShop {
    int stock;
    public int Stock { get; set; }
    public int Price {
        get { return stock > 1 ? 1 : 2; }
    }
    public Shop(int stock) { this.stock = stock; }
    void Sell(int count) {
        foreach (var x in new[] { 1 }) {
            if (count > 1 && x > 0) { } else if (count < 0) { }
        }
        var size = count switch { 1 => 1, _ => 2 };
        int Half(int n) { return n / 2; }
    }
}
interface IShop { void Open(); }
";
    // Sell: 1 + foreach + if + && + else if + 2 arms
    check(
        Language::CSharp,
        source,
        &[
            ("Shop.Price", 6, 1, 2, 0),
            ("Shop.Shop", 8, 1, 1, 0),
            ("Shop.Sell", 9, 7, 7, 2),
            ("Shop.Half", 14, 1, 1, 0),
        ],
    );
}

#[test]
fn rattle_is_rust_once_the_proofs_are_gone() {
    let source = r"#![dialect(Rust)]
ghost { from native.List use get_elem? };
struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}
impl Even {
    #[never_panics]
    fn check(&self, spec: bool) -> bool
        requires { (1 ≤ n) × { nested } }
        ensures sized { result ≡ true }
    {
        if spec {
            return true;
        }
        self.n == 0
    }
}
";
    check(Language::Rattle, source, &[("Even.check", 9, 9, 2, 1)]);
}

use codling_core::{
    Assessment, Commits, Coverage, History, Kind, Limits, Orders, Settings, base, compare, scan,
    scan_with, timeline,
};
use std::fs;
use std::path::Path;
use std::process::Command;

fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), files);
    dir
}

fn write(root: &Path, files: &[(&str, &str)]) {
    for (path, source) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
}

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

fn commit(root: &Path) {
    git(root, &["add", "-Af"]);
    git(root, &["commit", "-qm", "change", "--allow-empty"]);
}

fn tangled(name: &str, branches: usize) -> String {
    format!("def {name}(x):\n{}", "    if x: pass\n".repeat(branches))
}

fn knots(files: &[(&str, &str)]) -> Vec<Vec<String>> {
    let dir = repo(files);
    let scan = scan(dir.path());
    let cycles = codling_core::cycles(&scan);
    cycles.into_iter().map(|c| c.files).collect()
}

#[test]
fn finds_python_import_cycles() {
    let found = knots(&[
        ("src/shop/__init__.py", ""),
        ("src/shop/cart.py", "from . import price\n"),
        (
            "src/shop/price.py",
            "try:\n    from shop.tax import rate, base\nexcept ImportError:\n    pass\n",
        ),
        ("src/shop/tax.py", "import shop.cart\n"),
        // None of these run when the file is loaded, or at all.
        ("src/shop/late.py", "def a():\n    from shop import early\n"),
        ("src/shop/early.py", "from shop.late import a\n"),
        (
            "src/shop/typed.py",
            "if TYPE_CHECKING:\n    from shop.other import X\n",
        ),
        ("src/shop/other.py", "from shop.typed import Y\n"),
    ]);
    assert_eq!(
        found,
        [["src/shop/cart.py", "src/shop/price.py", "src/shop/tax.py"]]
    );
}

#[test]
fn finds_script_import_cycles_but_not_type_only_ones() {
    let found = knots(&[
        (
            "a/index.ts",
            "import { b } from '../b.js';\nexport const a = () => b;\n",
        ),
        ("b.ts", "export { a } from './a';\nexport const b = 1;\n"),
        (
            "c.ts",
            "import { D } from './d';\nexport const c = (x: D) => x;\n",
        ),
        (
            "d.ts",
            "import { c } from './c';\nexport interface D { x: typeof c }\n",
        ),
        ("e.js", "const f = require('./f').f;\n"),
        ("f.js", "require('./e');\n"),
        (
            "g.ts",
            "import type { H } from './h';\nexport const g = 1;\n",
        ),
        ("h.ts", "import { g } from './g';\nexport const h = g;\n"),
    ]);
    assert_eq!(found, [["a/index.ts", "b.ts"], ["e.js", "f.js"]]);
}

#[test]
fn finds_unused_functions_only_when_sure() {
    let dir = repo(&[
        (
            "a.py",
            "def _gone():\n    _gone()\n\ndef _used(): pass\n_used()\n\ndef public(): pass\n\n\
             @route\ndef _marked(): pass\n\ndef _by_name(): pass\n\ndef _get_year(): pass\n",
        ),
        (
            "b.py",
            "getattr(a, '_by_name')\ngetattr(a, '_get_%s' % x)\nclass A(B):\n    def _hook(self): pass\n",
        ),
        (
            "c.rs",
            "fn gone() {}\npub fn open() {}\nimpl Show for A { fn show(&self) {} }\n\
             fn _meant() {}\n#[no_mangle]\nfn exported() {}\n#[cfg(test)]\nmod tests { fn helper() {} }\n",
        ),
        (
            "d.go",
            "package d\nfunc gone2() {}\nfunc Open() {}\nfunc init() {}\n",
        ),
        (
            "e.ts",
            "function gone3() {}\nexport function open3() {}\nclass A { method() {} }\n",
        ),
    ]);
    let scan = scan(dir.path());
    let found = Assessment::new(&scan, &Limits::default());
    let names: Vec<_> = found
        .unused
        .iter()
        .map(|s| s.function.name.as_str())
        .collect();
    assert_eq!(names, ["_gone", "gone", "gone2", "gone3"]);
}

#[test]
fn groups_copies_and_counts_only_the_extra_ones() {
    let body = |name: &str| {
        format!(
            "def make_{name}({name}, size):
    total = 0
    for item in {name}.items:
        if item.ready and item.size > size:
            total += item.size * 2
        elif not item.ready:
            raise ValueError(f'{{item}} is late')
    while total > 100:
        total = total // 2 - 1
    try:
        {name}.save(total, force=True)
    except OSError as error:
        return [str(error), total]
    return {{'total': total, 'count': len({name}.items)}}
"
        )
    };
    let dir = repo(&[
        ("a.py", &body("a")),
        ("b.py", &body("b")),
        ("c.py", &body("c")),
    ]);
    let scan = scan(dir.path());
    let found = Assessment::new(&scan, &Limits::default());
    assert_eq!(found.copied.len(), 1);
    assert_eq!(found.copied[0].spots.len(), 3);
    assert_eq!(found.copied[0].extra_lines(), 28);
}

#[test]
fn thin_wrappers_are_not_copies() {
    let arguments: String = (0..12)
        .map(|i| format!("        option{i}=option{i},\n"))
        .collect();
    let wrapper = |name: &str| {
        format!(
            "def {name}(self, one, two):\n    log.info(one, extra=[two, {{'a': 1}}])\n    return self.send(\n        one,\n        *two,\n{arguments}    )\n"
        )
    };
    let dir = repo(&[("a.py", &(wrapper("admins") + &wrapper("managers")))]);
    let scan = scan(dir.path());
    let first = codling_core::Copies::new(&scan).of("a.py", 1);
    assert_eq!(first.len(), 1, "they do look alike");
    assert!(Assessment::new(&scan, &Limits::default()).copied.is_empty());
}

#[test]
fn a_commit_scans_the_same_as_the_files_on_disk() {
    let dir = repo(&[
        ("a.py", &tangled("a", 20)),
        ("skip/b.py", &tangled("b", 20)),
        ("ignored/c.py", &tangled("c", 20)),
        (".hidden/d.py", &tangled("d", 20)),
        ("node_modules/e.js", "function e() {}"),
        ("made.py", "# @generated\n"),
        ("pkg/package.json", "{}"),
        ("pkg/f.ts", "export const f = 1;\n"),
        (".gitignore", "ignored/\n"),
        (
            "codling.toml",
            "ignore = [\"skip/\"]\n[limits]\ncomplexity = 9\n",
        ),
    ]);
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    commit(root);
    let settings = Settings::read(root).unwrap();
    assert_eq!((settings.limits.complexity, settings.limits.lines), (9, 60));
    let on_disk = scan_with(root, &settings).unwrap();
    let committed = Commits::default().scan(root, "HEAD", &settings).unwrap();
    assert_eq!(on_disk, committed);
    let paths: Vec<_> = on_disk.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["a.py", "pkg/f.ts"]);
}

#[test]
fn compares_a_branch_with_where_it_started() {
    let dir = repo(&[("a.py", &tangled("a", 30)), ("b.py", &tangled("b", 30))]);
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    commit(root);
    git(root, &["switch", "-qc", "work"]);
    write(
        root,
        &[("a.py", &tangled("a", 5)), ("c.py", &tangled("c", 20))],
    );
    commit(root);
    fs::rename(root.join("b.py"), root.join("moved.py")).unwrap();

    let settings = Settings::default();
    let start = base(root, &settings).unwrap();
    let before = Commits::default().scan(root, &start, &settings).unwrap();
    let after = scan(root);
    let limits = Limits::default();
    let result = compare(
        &Assessment::new(&before, &limits),
        &Assessment::new(&after, &limits),
    );
    let names = |changes: &[codling_core::Change]| -> Vec<String> {
        changes.iter().map(|c| c.name.clone()).collect()
    };
    assert_eq!(names(&result.worse), ["c"]);
    assert_eq!(names(&result.better), ["a"]);
    assert!(result.power_after > result.power_before);

    // The branch does not touch the codling until it lands.
    let steps = timeline(root, &settings, 10).unwrap();
    assert_eq!(steps.len(), 1);
    git(root, &["checkout", "-qf", "main"]);
    git(root, &["merge", "-q", "--no-ff", "-m", "land", "work"]);
    let steps = timeline(root, &settings, 10).unwrap();
    assert_eq!(steps.len(), 2);
    assert!(steps[1].power() > steps[0].power());
    assert_eq!(steps, timeline(root, &settings, 10).unwrap());
    let since = Settings {
        since: Some(steps[1].commit[..12].to_string()),
        ..settings
    };
    assert_eq!(timeline(root, &since, 10).unwrap(), steps[1..]);
}

#[test]
fn reads_coverage_reports() {
    let dir = repo(&[
        ("src/a.py", &tangled("a", 20)),
        (
            "cart.go",
            "package shop\nfunc A(x int) {\n\tx++\n\tx++\n}\n",
        ),
    ]);
    let scan = scan(dir.path());
    let of = |report: &str, path: &str| {
        let file = scan.files.iter().find(|f| f.path == path).unwrap();
        Coverage::parse(report, &scan).of(path, &file.functions[0])
    };
    let lcov = "SF:/ci/work/src/a.py\nDA:1,1\nDA:2,0\nDA:3,4\nDA:4,0\nend_of_record\n";
    assert_eq!(of(lcov, "src/a.py"), Some(50));
    assert_eq!(of(lcov, "cart.go"), None);
    let go =
        "mode: set\nexample.com/shop/cart.go:2.15,3.5 1 1\nexample.com/shop/cart.go:4.2,5.2 1 0\n";
    assert_eq!(of(go, "cart.go"), Some(50));
}

#[test]
fn every_kind_of_debt_gets_a_turn() {
    let dir = repo(&[
        ("a.py", &format!("import b\n{}", tangled("a", 20))),
        ("b.py", &format!("import a\n{}", tangled("b", 40))),
        ("c.py", "def _gone(): pass\n"),
    ]);
    let root = dir.path();
    git(root, &["init", "-q"]);
    commit(root);
    let scan = scan(root);
    let settings = Settings::default();
    let found = Assessment::new(&scan, &settings.limits);
    let history = History::read(root, "HEAD", 100).unwrap();
    let orders = Orders::new(&scan, &found, &history, None, &settings);
    let turns: Vec<_> = orders
        .in_turns()
        .iter()
        .map(|o| (o.kind, o.name.as_str()))
        .collect();
    assert_eq!(
        turns,
        [
            (Kind::Tangled, "b"),
            (Kind::Circular, "import of b.py"),
            (Kind::Unused, "_gone"),
            (Kind::Tangled, "a"),
        ]
    );
}

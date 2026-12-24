use codling_core::{find_cycles, scan};
use codling_testing::TestRepo;

fn files_in_cycles(files: &[(&str, &str)]) -> Vec<Vec<String>> {
    let repo = TestRepo::with_files(files);
    let scan = scan(repo.root());
    let cycles = find_cycles(&scan);
    cycles.into_iter().map(|c| c.files).collect()
}

#[test]
fn finds_python_import_cycles() {
    let found = files_in_cycles(&[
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
    let found = files_in_cycles(&[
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

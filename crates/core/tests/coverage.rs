use codling_core::{Coverage, scan};
use codling_testing::{TestRepo, tangled};

#[test]
fn reads_coverage_reports() {
    let repo = TestRepo::with_files(&[
        ("src/a.py", &tangled("a", 20)),
        (
            "cart.go",
            "package shop\nfunc A(x int) {\n\tx++\n\tx++\n}\n",
        ),
    ]);
    let scan = scan(repo.root());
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

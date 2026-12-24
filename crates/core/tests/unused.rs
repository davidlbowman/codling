use codling_core::{Assessment, Limits, scan};
use codling_testing::TestRepo;

#[test]
fn finds_unused_functions_only_when_sure() {
    let repo = TestRepo::with_files(&[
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
    let scan = scan(repo.root());
    let assessment = Assessment::new(&scan, &Limits::default());
    let names: Vec<_> = assessment
        .unused
        .iter()
        .map(|s| s.function.name.as_str())
        .collect();
    assert_eq!(names, ["_gone", "gone", "gone2", "gone3"]);
}

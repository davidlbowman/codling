use codling_core::is_test;

#[test]
fn recognizes_tests_by_path() {
    for path in [
        "app/conftest.py",
        "src/login.e2e.ts",
        "types/index.test-d.ts",
        "a/tests/b.rs",
        "x_test.go",
        "a/b.spec.ts",
        "test_a.py",
        "k/gctesting/a.go",
    ] {
        assert!(is_test(path), "{path}");
    }
    for path in ["src/latest.rs", "contest/a.py", "src/attest.go"] {
        assert!(!is_test(path), "{path}");
    }
}

//! A rule about a name has to find every place that means it, however it is
//! written, and nothing else.

use codling_core::{Settings, Standards};
use codling_testing::TestRepo;

const CORE: &str = "[package]\nname = \"my-core\"\n";
const CLI: &str = "[package]\nname = \"cli\"\n";

/// Lines of `cli/src/a/b.rs` that go against a ban.
fn lines(ban: &str, code: &str) -> Vec<usize> {
    let standard = format!("intent = \"i\"\nin = [\"cli/src/a/b.rs\"]\nban = [{ban:?}]\n");
    let repo = TestRepo::with_files(&[
        ("codling/s.toml", &standard),
        ("core/Cargo.toml", CORE),
        (
            "core/src/lib.rs",
            "mod inner;\npub mod shapes;\npub use inner::{Thing, deep::run as start};\npub use shapes::*;\n",
        ),
        (
            "core/src/inner/mod.rs",
            "pub mod deep;\npub struct Thing;\n",
        ),
        ("core/src/inner/deep.rs", "pub fn run() {}\n"),
        (
            "core/src/shapes.rs",
            "pub enum Shape { Round, Flat }\npub fn other() {}\n",
        ),
        ("cli/Cargo.toml", CLI),
        ("cli/src/main.rs", "mod a;\nmod tools;\nfn main() {}\n"),
        (
            "cli/src/tools.rs",
            "pub use std::time::Instant as Clock;\npub fn help() {}\n",
        ),
        ("cli/src/a/mod.rs", "mod b;\nmod c;\nuse crate::tools;\n"),
        ("cli/src/a/c.rs", "pub fn x() {}\n"),
        ("cli/src/a/b.rs", code),
    ]);
    let standards = Standards::read(repo.root()).unwrap();
    let places = standards.places(repo.root(), &Settings::default());
    places.unwrap().iter().map(|p| p.line).collect()
}

#[track_caller]
fn assert_found(ban: &str, code: &str, expected: &[usize]) {
    assert_eq!(lines(ban, code), expected, "{ban} in\n{code}");
}

#[test]
fn every_way_to_write_a_name_is_found() {
    let ban = "std::time::Instant";
    for code in [
        "fn f() { std::time::Instant::now(); }",
        "fn f() { ::std::time::Instant::now(); }",
        "fn f() { core::time::Instant::now(); }",
        "fn f(at: Option<std::time::Instant>) {}",
        "fn f() { a::<std::time::Instant>(); }",
        "fn f() { b!(1, [std::time::Instant::now()]); }",
        "fn f() { <std::time::Instant as Clone>::clone(&x); }",
        "#[a(std::time::Instant)] struct S;",
    ] {
        assert_found(ban, code, &[1]);
    }
    for code in [
        "use std::time::Instant;\nfn f() { Instant::now(); }",
        "use std::time::Instant as Clock;\nfn f() { Clock::now(); }",
        "use std::{io, time::{Duration, Instant as I}};\nfn f(at: I) {}",
    ] {
        assert_found(ban, code, &[1, 2]);
    }
    for code in [
        "use std::time;\nfn f() { time::Instant::now(); }",
        "use std::time as t;\nfn f() { t::Instant::now(); }",
        "use std::time::*;\nfn f() { Instant::now(); }",
        "use std::time::{self};\nfn f() { time::Instant::now(); }",
        "use std::time;\nfn f() { use time as t; t::Instant::now(); }",
        "use crate::tools;\nfn f() { tools::Clock::now(); }",
        "use super::tools;\nfn f() { tools::Clock::now(); }",
        "use super::*;\nfn f() { tools::Clock::now(); }",
        "use super::super::tools as t;\nfn f() { t::Clock::now(); }",
    ] {
        assert_found(ban, code, &[2]);
    }
}

#[test]
fn a_name_that_means_something_else_is_not_found() {
    let ban = "std::time::Instant";
    for code in [
        "struct Instant;\nfn f() { Instant::now(); }",
        "use my_clock::Instant;\nfn f() { Instant::now(); }",
        "fn f() { struct Instant; Instant::now(); }",
        "use crate::tools::*;\nfn f() { Instant::now(); }",
        "// std::time::Instant\nconst A: &str = \"std::time::Instant\";",
        "use std::time::Duration;\nfn f() { time::Instant::now(); }",
        "use std::time::Instant;\nmod m { fn f() { Instant::now(); } }",
    ] {
        let found = lines(ban, code);
        assert!(!found.contains(&2), "{code}");
    }
}

#[test]
fn re_exports_are_the_thing_itself() {
    for ban in ["my_core::Thing", "my_core::inner::Thing"] {
        assert_found(ban, "fn f(a: my_core::Thing) {}", &[1]);
    }
    for ban in ["my_core::start", "my_core::inner::deep::run"] {
        assert_found(ban, "use my_core::start as go;\nfn f() { go(); }", &[1, 2]);
    }
    assert_found("my_core::inner", "fn f(a: my_core::Thing) {}", &[1]);
    assert_found(
        "my_core::shapes::other",
        "fn f() { my_core::other(); }",
        &[1],
    );
    assert_found("my_core::shapes::other", "fn f() { my_core::none(); }", &[]);
}

#[test]
fn macros_and_built_in_names_have_a_path_too() {
    assert_found(
        "std::println",
        "fn f() { println!(); std::println!(); }",
        &[1, 1],
    );
    assert_found("std::println", "fn f() { a!({ println!() }) }", &[1]);
    assert_found(
        "std::println",
        "macro_rules! println { () => {} }\nfn f() { println!(); }",
        &[],
    );
    assert_found(
        "std::println",
        "fn f() { let println = 1; g(println); }",
        &[],
    );
    assert_found(
        "std::string::String",
        "fn f(a: String) { String::new(); }",
        &[1, 1],
    );
}

#[test]
fn everything_in_a_module_can_be_kept_apart() {
    let ban = "crate::a::*";
    assert_found(ban, "use super::c;\nfn f() { c::x(); }", &[1, 2]);
    assert_found(ban, "use super::c::x;", &[1]);
    assert_found(ban, "fn f() { crate::a::b::g(); self::g(); }", &[]);
    assert_found(ban, "use crate::tools;\nuse super::*;", &[]);
    let ban = "my_core::Shape::*";
    assert_found(
        ban,
        "use my_core::Shape;\nfn f() { Shape::Round; Shape::all(); }",
        &[2],
    );
    assert_found(
        ban,
        "use my_core::Shape::*;\nfn f() { Flat; g(other); }",
        &[2],
    );
}

#[test]
fn a_whole_crate_can_be_banned() {
    for code in [
        "use rusqlite::*;",
        "use rusqlite::Connection;",
        "use rusqlite as db;\nfn f() { db::open(); }",
        "#[derive(rusqlite::Row)] struct A;",
        "fn f() { rusqlite::params!(1); }",
    ] {
        assert!(!lines("rusqlite::*", code).is_empty(), "{code}");
    }
    // Only the import is certain, because nobody here knows what is in it.
    let everything = "use rusqlite::*;\nfn f(a: u8) { Connection::open(b); }";
    assert_found("rusqlite::*", everything, &[1]);
    assert_found("rusqlite::Connection", everything, &[2]);
    assert_found(
        "rusqlite::*",
        "mod rusqlite {}\nfn f() { rusqlite::x(); }",
        &[],
    );
}

#[test]
fn a_swap_changes_every_use_and_its_import() {
    let standard = r#"
intent = "i"
in = ["src"]
except = ["src/new.rs"]
use = "crate::new::Fresh"
ban = ["crate::old::Stale"]
[swap]
"crate::old::Stale" = "crate::new::Fresh"
"#;
    let swapped = |code: &str| {
        let repo = TestRepo::with_files(&[
            ("codling/s.toml", standard),
            ("Cargo.toml", CLI),
            ("src/main.rs", "mod a;\nmod new;\nmod old;\n"),
            ("src/new.rs", "pub struct Fresh;\n"),
            ("src/old.rs", "pub struct Stale;\n"),
            ("src/a.rs", code),
        ]);
        let standards = Standards::read(repo.root()).unwrap();
        let settings = Settings::default();
        let files = standards.rewrite("s", repo.root(), &settings).unwrap();
        for file in &files {
            repo.write(&file.path, &file.text);
        }
        let places = standards.places(repo.root(), &settings).unwrap();
        let left = places
            .iter()
            .filter(|p| p.way != "crate::new::Fresh")
            .count();
        let text = std::fs::read_to_string(repo.root().join("src/a.rs")).unwrap();
        (text, left)
    };
    for (code, expected) in [
        (
            "use crate::old::Stale;\nuse std::io;\nfn f() { Stale::new(1); }\n",
            "use std::io;\nuse crate::new::Fresh;\nfn f() { Fresh::new(1); }\n",
        ),
        (
            "use crate::old::{Stale as S, other};\nfn f(s: S) { a!(S::b()); }\n",
            "use crate::old::{other};\nuse crate::new::Fresh;\nfn f(s: Fresh) { a!(Fresh::b()); }\n",
        ),
        (
            "struct Fresh;\nfn f(s: crate::old::Stale) {}\n",
            "struct Fresh;\nfn f(s: crate::new::Fresh) {}\n",
        ),
    ] {
        assert_eq!(swapped(code), (expected.to_string(), 0));
    }
    let shared = "pub use crate::old::Stale;\n";
    assert_eq!(
        swapped(shared),
        (shared.to_string(), 1),
        "others can use it"
    );
}

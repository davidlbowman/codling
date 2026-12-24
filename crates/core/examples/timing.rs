//! Times each stage of the analysis: `cargo run --release --example timing REPO`
#![expect(clippy::disallowed_methods, clippy::disallowed_macros)]

use codling_core::{Assessment, CopyIndex, Limits, find_cycles, scan};
use std::path::Path;
use std::time::Instant;

fn main() {
    let path = std::env::args().nth(1).expect("pass the path of a repo");
    let scan = time("scan", || scan(Path::new(&path)));
    let index = time("index copies", || CopyIndex::new(&scan));
    time("group copies", || index.groups());
    time("find cycles", || find_cycles(&scan));
    time("assess everything", || {
        Assessment::new(&scan, &Limits::default())
    });
}

fn time<T>(stage: &str, run: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let result = run();
    println!("{stage:<18} {:>9.1?}", started.elapsed());
    result
}

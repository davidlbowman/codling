use codling_core::*;
use std::time::Instant;
fn main() {
    let root = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let t = Instant::now();
    let s = scan(&root);
    eprintln!("scan {:?}", t.elapsed());
    let t = Instant::now();
    let c = Copies::new(&s);
    eprintln!("index {:?}", t.elapsed());
    let t = Instant::now();
    let n = c.groups().len();
    eprintln!("groups {n} {:?}", t.elapsed());
    let t = Instant::now();
    let n = cycles(&s).len();
    eprintln!("cycles {n} {:?}", t.elapsed());
    let t = Instant::now();
    let a = Assessment::new(&s, &Limits::default());
    eprintln!("assess {} {:?}", a.unused.len(), t.elapsed());
    let t = Instant::now();
    drop(c);
    drop(a);
    drop(s);
    eprintln!("drop {:?}", t.elapsed());
}

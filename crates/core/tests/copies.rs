use codling_core::{Copies, scan};
use std::fs;

const ORIGINAL: &str = "
function total(items, tax) {
  let sum = 0;
  for (const item of items) {
    if (item.price > 10 && item.active) {
      sum += item.price * item.count;
    } else if (item.gift) {
      sum += item.fee;
    }
  }
  if (sum < 0) { throw new Error('negative'); }
  return Math.round(sum * (1 + tax));
}
";

#[test]
fn finds_renamed_copies_but_not_lookalikes() {
    let dir = tempfile::tempdir().unwrap();
    let copy = ORIGINAL
        .replace("total", "refund")
        .replace("sum", "amount")
        .replace("items", "rows")
        .replace("10", "99")
        .replace("  let", "  // a comment\n  let");
    // The same shape, but working on different fields.
    let lookalike = ORIGINAL
        .replace("price", "width")
        .replace("active", "open")
        .replace("count", "height")
        .replace("gift", "wide")
        .replace("fee", "depth")
        .replace("round", "floor");
    fs::write(dir.path().join("a.js"), ORIGINAL).unwrap();
    fs::write(dir.path().join("b.js"), &copy).unwrap();
    fs::write(dir.path().join("c.js"), lookalike).unwrap();
    fs::write(dir.path().join("d.test.js"), copy).unwrap();

    let scan = scan(dir.path());
    let copies = Copies::new(&scan);
    let found: Vec<_> = copies
        .of("a.js", 2)
        .into_iter()
        .map(|c| (c.path, c.name, c.similarity))
        .collect();
    assert_eq!(found, [("b.js".to_string(), "refund".to_string(), 100)]);
    assert!(copies.of("a.js", 99).is_empty());
}

use codling_core::{Assessment, CopyIndex, Limits, scan};
use codling_testing::TestRepo;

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
    let repo = TestRepo::with_files(&[
        ("a.js", ORIGINAL),
        ("b.js", &copy),
        ("c.js", &lookalike),
        ("d.test.js", &copy),
    ]);

    let scan = scan(repo.root());
    let index = CopyIndex::new(&scan);
    let found: Vec<_> = index
        .copies_of("a.js", 2)
        .into_iter()
        .map(|c| (c.path, c.name, c.similarity))
        .collect();
    assert_eq!(found, [("b.js".to_string(), "refund".to_string(), 100)]);
    assert!(index.copies_of("a.js", 99).is_empty());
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
    let repo = TestRepo::with_files(&[
        ("a.py", &body("a")),
        ("b.py", &body("b")),
        ("c.py", &body("c")),
    ]);
    let scan = scan(repo.root());
    let found = Assessment::new(&scan, &Limits::default());
    let [group] = found.copied.as_slice() else {
        panic!("one group, not {:?}", found.copied);
    };
    assert_eq!(group.spots().count(), 3);
    assert_eq!(group.extra_lines(), 28);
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
    let repo = TestRepo::with_files(&[("a.py", &(wrapper("admins") + &wrapper("managers")))]);
    let scan = scan(repo.root());
    let copies = CopyIndex::new(&scan).copies_of("a.py", 1);
    assert_eq!(copies.len(), 1, "they do look alike");
    assert!(Assessment::new(&scan, &Limits::default()).copied.is_empty());
}

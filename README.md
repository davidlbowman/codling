# Codling

Codling finds the technical debt that costs you most, tells you or your coding agent how to fix it, and checks that the fix worked. Your partner is a codling: a small creature born from your code that evolves and fights as the debt comes down.

> **Early development.** The analysis works. The creature is still an egg.

## Planned for v1

- **Ranked work orders** for you or your coding agent, based on code structure and git history
- **A pet that shows your team when the code needs attention**, without blocking anyone's work
- **Deterministic results:** no AI model scores or judges anything
- **Built for big repos:** monorepos and millions of lines, analyzed in Rust
- **Bosses and evolution** driven only by real, verified fixes

## Try it

Run it inside a repo with git history:

```sh
npx codling-cli               # the most costly debt to fix, as a work order
npx codling-cli next --json   # the same, for agents
npx codling-cli scan          # measure every function
```

To build it with Rust instead: `cargo install --git https://github.com/davidlbowman/codling codling`

It analyzes Go, JavaScript, Python, Rust and TypeScript.

## Does the ranking work?

`codling-eval` goes back 1,500 commits in a repo, ranks the functions with debt, and checks which ones later needed bug fixes. A score of 0 is random order and 100 is perfect foresight.

| Ranking | 8 repos used for tuning | 4 repos kept aside |
| --- | --- | --- |
| **Codling** | **57** | **36** |
| Longest first | 37 | 31 |
| Most complex first | 38 | 17 |

These scores are from commit `6a38075`. The repos kept aside were scrapy, etcd, clap and webpack, checked once after the formula was chosen. A commit counts as a fix if its message says so, which is only approximate.

```sh
cargo run --release -p codling-eval -- path/to/repo
```

Run it before and after changing the ranking formula, and use new repos for the final check.

## License

MIT

# What others measured about rules for code

Read on 2026-12-24.

| Rule | Effect | Limits |
| --- | --- | --- |
| A fast hasher instead of the standard one | [28% to 64% slower](https://github.com/rust-lang/rust/issues/69153) without it, in the Rust compiler | Keys that nobody hostile chooses |
| The same features for all crates of a workspace | [717 to 418 seconds](https://github.com/guppy-rs/hakari-on-omicron-perf) over 14 builds | One large workspace |
| One program for all integration tests | [126 to 73 seconds](https://github.com/rust-lang/cargo/pull/5022#issuecomment-364691154) to build them | 2018. Slower after a change to a test |
| `codegen-units = 1` | [2.6% fewer cycles, 14% smaller](https://github.com/rust-lang/rust/pull/115554) | We have it |
| Another allocator | [9% to 27% less time](https://github.com/astral-sh/ruff/pull/2768) in ruff | More memory, also in our race |
| No barrel files in TypeScript | [75% fewer build minutes](https://www.atlassian.com/blog/atlassian-engineering/faster-builds-when-removing-barrel-files) | One company about itself |

**Lint warnings hardly predict bugs:** [no difference that matters](https://arxiv.org/abs/1908.11590) in 33 Java projects, [10 of 88 rules](https://repository.tudelft.nl/file/File_40e3704d-b085-48d9-907a-5b6e1c38c3bf) better than chance in another, and three bug finders together caught [4.5% of 594 bugs](https://software-lab.org/publications/ase2018_static_bug_detectors_study.pdf).

**Nobody measured**, as far as we could find: banning `unwrap`, typed errors instead of text, `unreachable_pub`, or `expect` instead of `allow`. We have standards for all four. They are opinions.

#!/usr/bin/env python3
"""Does each rule find what its sentence promises? Free, and takes seconds.

    score.py [--split test] [--only rust-files] [--show 10] [--save]

`cases/STANDARD/SPLIT/` has code written by someone who only knew the sentence and
not the rule. Lines that go against it end with `//~`. `//?` marks lines that people
would argue about, which count neither way. `//<` is where the problem of the next
`//~` starts, so finding either is finding it. A mark counts for its whole statement,
because rules may report another line of it. Imports in a file with marks count
neither way. This runs the real program on all of it.

Improve rules on `dev`. `test` decides, and is only looked at as a number.
`baseline.json` has the last scores, and --save replaces them.
"""

import argparse
import json
import re
import shutil
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOP = HERE.parents[2]
LIBRARY = TOP / "crates/core/src/standards/library"
BASELINE = HERE / "baseline.json"
COUNTS = ("marked", "found", "false")
# What the cases use, for the rules that need code that builds.
CRATES = {
    "tokio": '{ version = "1", features = ["full"] }',
    "serde": '{ version = "1", features = ["derive"] }',
    "clap": '{ version = "4", features = ["derive"] }',
    "uuid": '{ version = "1", features = ["v4", "v7"] }',
    "rand": '"0.9"',
}
IMPORT = re.compile(r"\s*(pub(\(\w+\))? )?use\b|import\b|from\s+\S+\s+import\b")
MARK = re.compile(r"\s*(?://\s*|\{/\*\s*|#\s*)([~?<])\s*(?:\*/\})?\s*$")


def lay_out(name, split, directory):
    """One package with every case as a module, without the marks."""
    wrong, unclear, crates = [], set(), set()
    modules = {"home": [], "": ["mod home;"]}
    top = HERE / "cases" / name / split
    for case in sorted(p for p in top.rglob("*") if p.is_file()):
        lines = case.read_text().splitlines()
        is_home = lines and lines[0].strip() in ("// in home", "# in home")
        is_public = lines and lines[0].strip() == "// in public"
        stem = re.sub(r"\W", "_", case.stem)
        path = f"src/{'home/' if is_home else ''}{stem}.rs"
        if case.suffix != ".rs":
            path = place_in_package(case.relative_to(top).as_posix(), is_home)
        crates |= needed_crates(lines)
        case_wrong, case_unclear = read_marks(path, lines)
        wrong += case_wrong
        unclear |= case_unclear
        target = directory / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("\n".join(MARK.sub("", line) for line in lines) + "\n")
        modules["home" if is_home else ""].append(f"{'pub ' if is_public else ''}mod {stem};")
    if name.startswith("rust-"):
        write_crate(directory, modules, crates)
    return wrong, unclear


def place_in_package(path, is_home):
    """Names and folders stay, because they can say what a file is for."""
    if path.startswith(("src/", "packages/")):
        return path
    return f"src/home/{path}" if is_home else f"src/{path}"


def needed_crates(lines):
    needs = [line.split(":")[1] for line in lines if line.startswith("// needs:")]
    return {name.strip() for names in needs for name in names.split(",")}


def read_marks(path, lines):
    """What goes against the sentence, with every place that counts as finding it,
    and the places that count neither way."""
    wrong, unclear, starts = [], set(), set()
    end = python_end if path.endswith(".py") else statement_end
    for number, line in enumerate(lines, 1):
        mark = MARK.search(line)
        if not mark:
            continue
        places = {(path, n) for n in range(number, end(lines, number) + 1)}
        if mark[1] == "?":
            unclear |= places
        elif mark[1] == "<":
            starts |= places
        else:
            wrong.append(((path, number), places | starts))
            starts = set()
    if wrong:
        # Part of the same problem. In a file without one, it is a false alarm.
        unclear |= {(path, n) for n, line in enumerate(lines, 1) if IMPORT.match(line)}
    return wrong, unclear


def python_end(lines, number):
    """The same for Python, where only an open bracket makes a statement go on."""
    open_brackets = 0
    while True:
        line = MARK.sub("", lines[number - 1])
        open_brackets += sum(line.count(b) for b in "([{") - sum(line.count(b) for b in ")]}")
        if number == len(lines) or open_brackets <= 0 and not line.endswith("\\"):
            return number
        number += 1


def write_crate(directory, modules, crates):
    (directory / "src/home").mkdir(parents=True, exist_ok=True)
    (directory / "src/home/mod.rs").write_text("\n".join(modules["home"]) + "\n")
    (directory / "src/lib.rs").write_text("\n".join(modules[""]) + "\n")
    needed = "".join(f"{c} = {CRATES.get(c, '\"*\"')}\n" for c in sorted(crates))
    (directory / "Cargo.toml").write_text(
        f'[package]\nname = "cases"\nedition = "2024"\n\n[dependencies]\n{needed}'
    )
    shutil.copy(TOP / "rust-toolchain.toml", directory)


def statement_end(lines, number):
    """The last line of the statement that starts on line `number`."""
    while number < len(lines) and not MARK.sub("", lines[number - 1]).rstrip().endswith((";", "{", "}", ",")):
        number += 1
    return number


def score(name, split, codling):
    with tempfile.TemporaryDirectory() as directory:
        directory = Path(directory)
        wrong, unclear = lay_out(name, split, directory)
        standard = (LIBRARY / f"{name}.toml").read_text().replace("<home>", "src/home")
        (directory / "codling").mkdir()
        (directory / "codling" / f"{name}.toml").write_text(standard)
        subprocess.run(["git", "init", "-q"], cwd=directory, check=True)
        done = subprocess.run(
            [codling, "standard", "--json"], cwd=directory, capture_output=True, text=True
        )
        if done.returncode:
            return {"broken": done.stderr[-600:]}
        report = json.loads(done.stdout)
        chosen = {s["name"]: s["use"] for s in report["standards"]}
        found = {
            (p["path"], p["line"]) for p in report["places"] if p["way"] != chosen[p["standard"]]
        }
        source = lambda at: (directory / at[0]).read_text().splitlines()[at[1] - 1].strip()
        missed = [at for at, places in wrong if not places & found]
        false = sorted(found - unclear - set().union(*(places for _, places in wrong)))
        return {
            "marked": len(wrong), "found": len(wrong) - len(missed), "false": len(false),
            "missed_lines": [f"{p}:{n}  {source((p, n))}" for p, n in missed],
            "wrong_lines": [f"{p}:{n}  {source((p, n))}" for p, n in false],
        }


def percent(part, whole):
    return f"{part / whole:.0%}" if whole else "-"


def main():
    parser = argparse.ArgumentParser(usage=__doc__)
    parser.add_argument("--split", default="dev", choices=["dev", "test"])
    parser.add_argument("--only")
    parser.add_argument("--show", type=int, default=0, help="how many wrong answers to print for each")
    parser.add_argument("--save", action="store_true")
    parser.add_argument("--codling", default=str(TOP / "target/debug/codling"))
    args = parser.parse_args()
    names = sorted(d.name for d in (HERE / "cases").iterdir() if (d / args.split).is_dir())
    names = [n for n in names if not args.only or n == args.only]
    with ThreadPoolExecutor(8) as pool:
        results = dict(zip(names, pool.map(lambda n: score(n, args.split, args.codling), names)))
    saved = json.loads(BASELINE.read_text()) if BASELINE.exists() else {}
    print_scores(args, results, saved.get(args.split, {}))
    if args.save:
        kept = {n: {k: r[k] for k in COUNTS} for n, r in results.items() if "broken" not in r}
        saved[args.split] = dict(sorted((saved.get(args.split, {}) | kept).items()))
        BASELINE.write_text(json.dumps(saved, indent=1) + "\n")


def print_scores(args, results, before):
    print(f"{'on ' + args.split:<32}{'found':>14}{'right':>8}   before")
    for name, result in results.items():
        if "broken" in result:
            print(f"{name:<32}{'BROKEN':>14}  {result['broken'][-160:].strip()}")
            continue
        old = before.get(name)
        print(row(name, result) + (f"   {old['found']} of {old['marked']}, {old['false']} wrong" if old else ""))
        # Nobody should improve a rule by reading the answers of the test.
        if args.split == "dev":
            print_mistakes(result, args.show)
    counted = [r for r in results.values() if "broken" not in r]
    print(row("all", {key: sum(r[key] for r in counted) for key in COUNTS}))


def row(name, result):
    of = f"{percent(result['found'], result['marked'])} of {result['marked']}"
    return f"{name:<32}{of:>14}{percent(result['found'], result['found'] + result['false']):>8}"


def print_mistakes(result, most):
    for what in ("missed", "wrong"):
        for line in result[f"{what}_lines"][:most]:
            print(f"    {what:<7} {line[:130]}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Does each rule find what its sentence promises? Free, and takes seconds.

    score.py [--split test] [--only rust-files] [--show 10] [--save]

`cases/STANDARD/SPLIT/` has code written by someone who only knew the sentence and
not the rule. Lines that go against it end with `//~`. `//?` marks lines that people
would argue about, which count neither way. This runs the real program on all of it.

Improve rules on `dev`. `test` decides, and is only looked at as a number.
`baseline.json` has the last scores, and --save replaces them.
"""

import argparse
import json
import re
import shutil
import subprocess
import tempfile
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOP = HERE.parents[2]
LIBRARY = TOP / "crates/core/src/standards/library"
BASELINE = HERE / "baseline.json"
MARK = re.compile(r"\s*(?://\s*|\{/\*\s*)([~?])\s*(?:\*/\})?\s*$")


def lay_out(name, split, directory):
    """One package with every case as a module, without the marks."""
    wrong, unclear = set(), set()
    modules = {"home": ["#![allow(warnings)]"], "": ["#![allow(warnings)]", "mod home;"]}
    for case in sorted((HERE / "cases" / name / split).iterdir()):
        lines = case.read_text().splitlines()
        is_home = lines and lines[0].strip() == "// in home"
        is_public = lines and lines[0].strip() == "// in public"
        stem = re.sub(r"\W", "_", case.stem)
        path = f"src/{'home/' if is_home else ''}{stem}{case.suffix}"
        for number, line in enumerate(lines, 1):
            if mark := MARK.search(line):
                (wrong if mark[1] == "~" else unclear).add((path, number))
        target = directory / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("\n".join(MARK.sub("", line) for line in lines) + "\n")
        modules["home" if is_home else ""].append(f"{'pub ' if is_public else ''}mod {stem};")
    if name.startswith("rust-"):
        (directory / "src/home").mkdir(parents=True, exist_ok=True)
        (directory / "src/home/mod.rs").write_text("\n".join(modules["home"][1:]) + "\n")
        (directory / "src/lib.rs").write_text("\n".join(modules[""]) + "\n")
        (directory / "Cargo.toml").write_text('[package]\nname = "cases"\nedition = "2024"\n')
        shutil.copy(TOP / "rust-toolchain.toml", directory)
    return wrong, unclear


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
        missed = sorted(wrong - found)
        false = sorted(found - wrong - unclear)
        return {
            "marked": len(wrong), "found": len(wrong & found), "false": len(false),
            "missed_lines": [f"{p}:{n}  {source((p, n))}" for p, n in missed],
            "false_lines": [f"{p}:{n}  {source((p, n))}" for p, n in false],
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
    saved = json.loads(BASELINE.read_text()) if BASELINE.exists() else defaultdict(dict)
    before = saved.get(args.split, {})
    print(f"{'on ' + args.split:<32}{'found':>14}{'right':>8}   before")
    total = defaultdict(int)
    for name, r in results.items():
        if "broken" in r:
            print(f"{name:<32}{'BROKEN':>14}  {r['broken'].strip().splitlines()[-1][:120]}")
            continue
        for key in ("marked", "found", "false"):
            total[key] += r[key]
        old = before.get(name)
        was = f"{percent(old['found'], old['marked'])}, {percent(old['found'], old['found'] + old['false'])}" if old else ""
        of = f"{percent(r['found'], r['marked'])} of {r['marked']}"
        print(f"{name:<32}{of:>14}{percent(r['found'], r['found'] + r['false']):>8}   {was}")
        # Nobody should improve a rule by reading the answers of the test.
        if args.split == "dev":
            for line in r["missed_lines"][: args.show]:
                print(f"    missed  {line[:130]}")
            for line in r["false_lines"][: args.show]:
                print(f"    wrong   {line[:130]}")
    if total["marked"]:
        of = f"{percent(total['found'], total['marked'])} of {total['marked']}"
        print(f"{'all':<32}{of:>14}{percent(total['found'], total['found'] + total['false']):>8}")
    if args.save and not args.only:
        keep = {n: {k: r[k] for k in ("marked", "found", "false")} for n, r in results.items() if "broken" not in r}
        BASELINE.write_text(json.dumps(dict(saved) | {args.split: keep}, indent=1) + "\n")


if __name__ == "__main__":
    main()

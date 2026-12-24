#!/usr/bin/env python3
"""Races a codebase against itself with one change, and says which is better.

    dev/evals/ladder/race.py REPO --change CMD --build CMD --test CMD --run CMD [--run CMD]
    dev/evals/ladder/race.py REPO --standard FILE --instead-of NAME --build ...

With --standard, the change is what `codling standard move` makes of it, after
--change if there is one, such as adding a package. --instead-of drops the
standard that does the same job now.

REPO is only read. Its last commit is copied three times: as it is, as it is
again, and with the change. CMD is run by sh in the top directory of a copy.

The second copy is there to keep us honest. It cannot be better or worse, so
whatever it seems to gain is noise, and a change has to gain more than that.
Without a clear difference, the answer is that nobody can tell. Both versions
have to pass the tests and print the same.
"""

import argparse
import hashlib
import json
import math
import os
import random
import shlex
import shutil
import statistics
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

VERSIONS = ["now", "again", "changed"]
MEASURES = {"cpu": "s", "time": "s", "memory": "MB"}
# Smaller differences are not worth a change, even when they are real.
WORTH_IT = 0.02
SURE = 0.01
FEWEST_ROUNDS = 12
RESAMPLES = 20_000


def main():
    args = parse()
    race = Path(args.keep) / time.strftime("%Y%m%d-%H%M%S")
    race.mkdir(parents=True)
    copies = {version: race / version for version in VERSIONS}
    try:
        run_race(args, race, copies)
    finally:
        # They take gigabytes, also when a race fails.
        if not args.keep_copies:
            for copy in copies.values():
                shutil.rmtree(copy, ignore_errors=True)


def run_race(args, race, copies):
    with ThreadPoolExecutor(len(VERSIONS)) as pool:
        list(pool.map(lambda v: prepare(args, copies[v], v), VERSIONS))
    changed = git(copies["changed"], "diff", "HEAD", "--shortstat").strip()
    print(f"{race}\nchange: {changed or 'nothing'}")
    if args.size:
        now, after = ((copies[v] / args.size).stat().st_size for v in ("now", "changed"))
        print(f"size: {now / 1e6:.2f} -> {after / 1e6:.2f} MB  {after / now - 1:+.1%}")
    results = {run: measure(args, run, copies) for run in args.run}
    (race / "samples.json").write_text(json.dumps(results))
    for run, samples in results.items():
        report(run, samples, SURE / (len(results) * len(MEASURES)))


def parse():
    parser = argparse.ArgumentParser(usage=__doc__)
    parser.add_argument("repo")
    parser.add_argument("--change")
    parser.add_argument("--standard", type=Path, help="a standard to move the code to")
    parser.add_argument("--instead-of", help="the name of the standard it replaces")
    parser.add_argument("--size", help="a file that --build makes, to compare its size")
    parser.add_argument("--build", required=True)
    parser.add_argument("--test", required=True)
    parser.add_argument("--run", required=True, action="append")
    parser.add_argument("--seconds", type=float, default=60, help="how long to race, in all")
    parser.add_argument("--keep", default=os.path.expanduser("~/.cache/codling-ladder"))
    parser.add_argument("--keep-copies", action="store_true")
    args = parser.parse_args()
    if not args.change and not args.standard:
        parser.error("say what changes, with --change or --standard")
    return args


def prepare(args, copy, version):
    subprocess.run(["git", "clone", "--quiet", args.repo, copy], check=True)
    if version == "changed":
        if args.change:
            shell(args.change, copy, "the change")
        if args.standard:
            move(args.standard, args.instead_of, copy)
        git(copy, "add", "--all", "--intent-to-add")
    shell(args.build, copy, f"building {version}")
    # The second copy is the same code, so it would pass the same tests.
    if version != "again":
        shell(args.test, copy, f"the tests of {version}")


def move(standard, rival, copy):
    if rival:
        shell(f"codling standard remove {shlex.quote(rival)}", copy, f"dropping {rival}")
    name = standard.stem
    shutil.copy(standard, copy / "codling")
    shell(f"codling standard move {shlex.quote(name)}", copy, f"moving to {name}")
    counts = json.loads(shell("codling standard --json", copy, "counting old places"))
    chosen = next(s["use"] for s in counts["standards"] if s["name"] == name)
    old = [p for p in counts["places"] if p["standard"] == name and p["way"] != chosen]
    left = [f"{p['path']}:{p['line']}" for p in old]
    if left:
        sys.exit(f"{len(left)} places did not move, so this would race a mix: {left[:10]}")


def shell(command, directory, what):
    done = subprocess.run(command, shell=True, cwd=directory, capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"{what} failed\n{(done.stdout + done.stderr)[-4000:]}")
    return done.stdout


def git(directory, *args):
    return subprocess.run(
        ["git", *args], cwd=directory, check=True, capture_output=True, text=True
    ).stdout


def measure(args, run, copies):
    """One sample of every version in each round, in a new order each time, so
    that a computer getting slower or faster hits all of them."""
    order = random.Random(run)
    answers = {version: once(run, copies[version])[1] for version in VERSIONS}
    if len(set(answers.values())) > 1:
        sys.exit(f"the change makes `{run}` print something else, so it is not only an improvement")
    samples = {version: [] for version in VERSIONS}
    end = time.monotonic() + args.seconds / len(args.run)
    while time.monotonic() < end or len(samples["now"]) < FEWEST_ROUNDS:
        for version in order.sample(VERSIONS, len(VERSIONS)):
            samples[version].append(once(run, copies[version])[0])
    return samples


def once(run, directory):
    started = time.monotonic()
    process = subprocess.Popen(
        run, shell=True, cwd=directory, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL
    )
    answer = hashlib.file_digest(process.stdout, "sha256").hexdigest()
    _, status, used = os.wait4(process.pid, 0)
    process.returncode = os.waitstatus_to_exitcode(status)
    if process.returncode:
        sys.exit(f"`{run}` failed in {directory}")
    return {
        "time": time.monotonic() - started,
        "cpu": used.ru_utime + used.ru_stime,
        "memory": used.ru_maxrss / 1024,
    }, answer


def report(run, samples, sure):
    """The more numbers there are, the more likely it is that one looks good by
    chance, so each has to be surer."""
    print(f"\n{run}\n{len(samples['now'])} rounds")
    for name, unit in MEASURES.items():
        values = {v: [sample[name] for sample in samples[v]] for v in VERSIONS}
        now, changed = (statistics.median(values[v]) for v in ("now", "changed"))
        gain, noise, chance = compare(values)
        print(
            f"  {name:<7} {now:>9.3f} -> {changed:>9.3f} {unit:<3} {gain:>+7.1%}"
            f"  (same code {noise:+.1%}, chance {chance:.4f})  {verdict(gain, noise, chance <= sure)}"
        )


def compare(values):
    ratios = [math.log(c / n) for c, n in zip(values["changed"], values["now"])]
    same = [math.log(a / n) for a, n in zip(values["again"], values["now"])]
    gain, noise = (math.expm1(statistics.median(r)) for r in (ratios, same))
    return gain, noise, chance_of(ratios)


def chance_of(ratios):
    """How often a difference this large comes up when which is which is random."""
    flip = random.Random(0)
    total = abs(sum(ratios))
    hits = sum(
        abs(sum(r if flip.random() < 0.5 else -r for r in ratios)) >= total
        for _ in range(RESAMPLES)
    )
    return (hits + 1) / (RESAMPLES + 1)


def verdict(gain, noise, is_sure):
    if not is_sure or abs(gain) < max(WORTH_IT, 2 * abs(noise)):
        return "nobody can tell"
    return "BETTER" if gain < 0 else "WORSE"


if __name__ == "__main__":
    main()

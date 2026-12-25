#!/usr/bin/env python3
"""Says what an experiment showed, by the rules in PLAN.md.

    judge.py EXPERIMENT A B --whole TASK ... [--places N]

Compares version B with version A, for each model alone. `--whole` names the tasks
that change the whole job, and only those decide about cost. `--places` compares the
share of new places that are of kind N, counted from 0, instead of cost.
"""

import argparse
import json
import math
import random
import statistics
from collections import defaultdict
from pathlib import Path

ROUNDS = 5000


def groups(runs, value, versions):
    """The values of both versions for each task, where both have some."""
    by_task = defaultdict(lambda: ([], []))
    for run in runs:
        if run["version"] in versions and value(run) is not None:
            by_task[run["task"]][versions.index(run["version"])].append(value(run))
    return {task: pair for task, pair in sorted(by_task.items()) if all(pair)}


def difference(pairs):
    """Every task counts as much as any other."""
    return statistics.mean(statistics.mean(b) - statistics.mean(a) for a, b in pairs)


def shuffled(pairs, chance):
    for a, b in pairs:
        both = a + b
        chance.shuffle(both)
        yield both[: len(a)], both[len(a) :]


def chance_of(pairs):
    """How often mixing up the versions within each task gives as big a difference."""
    chance = random.Random(1)
    seen = abs(difference(pairs))
    hits = sum(abs(difference(list(shuffled(pairs, chance)))) >= seen - 1e-12 for _ in range(ROUNDS))
    return (hits + 1) / (ROUNDS + 1)


def interval(pairs):
    """Every shift of B that the test above would not rule out at 0.05."""
    middle = difference(pairs)

    def edge(direction):
        near, far = 0.0, 4.0
        for _ in range(14):
            step = (near + far) / 2
            shift = middle + direction * step
            moved = [(a, [x - shift for x in b]) for a, b in pairs]
            near, far = (step, far) if chance_of(moved) > 0.05 else (near, step)
        return middle + direction * near

    return edge(-1), edge(1)


def judge_model(args, runs):
    versions = [args.a, args.b]
    finished = [r for r in runs if r["finished"]]
    print(f"  left out because they did not finish: {len(runs) - len(finished)}")
    passed = groups(finished, lambda r: float(r["passed"]), versions)
    for task, (a, b) in passed.items():
        print(f"  {task:<12} passed {sum(a):.0f}/{len(a)} and {sum(b):.0f}/{len(b)}")
    pairs = list(passed.values())
    print(f"  passing: {difference(pairs):+.0%} in {args.b}, by chance {chance_of(pairs):.3f}")
    if args.places is not None:
        share = groups(finished, lambda r: share_of(r, args.places), versions)
        for task, (a, b) in share.items():
            print(f"  {task:<12} share {statistics.median(a):.0%} and {statistics.median(b):.0%}")
        pairs = list(share.values())
        print(f"  share: {difference(pairs):+.0%} in {args.b}, by chance {chance_of(pairs):.4f}")
        return
    cost = groups(finished, lambda r: math.log(r["written"]) if r["written"] else None, versions)
    for task, (a, b) in cost.items():
        print(f"  {task:<12} wrote {math.exp(difference([(a, b)])):.2f} times as much in {args.b}")
    whole = [pair for task, pair in cost.items() if task in args.whole]
    low, high = interval(whole)
    ratio = math.exp(difference(whole))
    print(f"  whole job: {ratio:.2f} times as much, 95% between {math.exp(low):.2f} and {math.exp(high):.2f}")


def share_of(run, kind):
    added = [max(0, change) for change in run["places"]]
    return added[kind] / sum(added) if sum(added) else None


def main():
    parser = argparse.ArgumentParser(usage=__doc__)
    parser.add_argument("experiment", type=Path)
    parser.add_argument("a")
    parser.add_argument("b")
    parser.add_argument("--whole", nargs="*", default=[])
    parser.add_argument("--places", type=int)
    args = parser.parse_args()
    results = (args.experiment / "results.jsonl").read_text().splitlines()
    by_model = defaultdict(list)
    for run in map(json.loads, results):
        by_model[run["model"]].append(run)
    for model, runs in sorted(by_model.items()):
        print(f"{model}, {args.b} against {args.a}")
        judge_model(args, [r for r in runs if r["version"] in (args.a, args.b)])


if __name__ == "__main__":
    main()

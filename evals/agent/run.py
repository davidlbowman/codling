#!/usr/bin/env python3
"""Do Codling's work orders help a coding agent?

Every task runs twice on its own copy of the repo with the same target. The
`guided` agent gets the work order and can run `codling check`. The `plain` agent
is only told what to refactor. Afterwards the project's original tests decide
whether it still works, and Codling measures the debt.

    python3 evals/agent/run.py evals/agent/tasks.json results/ --codling target/release/codling

`tasks.json` expects clones of Django and Celery in `repos/`, and a virtualenv
with each project's test requirements in `$ENVS/django` and `$ENVS/celery`.

This starts real agents with `claude -p`, which costs money. `--budget` is the
most each run may spend.
"""

import argparse
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

RULES = """Keep behavior exactly the same and do not add features. Do not change \
existing tests. You can run the tests with `{test}`. Work until the tests pass, \
then stop. Do not commit."""

PLAIN = """Refactor `{name}` in {path} (line {line}) to pay down its technical debt \
and make it easier to maintain.

""" + RULES

GUIDED = """Pay down this technical debt. Here is the work order:

{order}

Run `{codling} check` to see what your changes did to the debt. You are done when \
everything under `done` holds and nothing is listed as worse.

""" + RULES


def sh(args, cwd, env=None, timeout=900):
    env = {**os.environ, **(env or {})}
    try:
        return subprocess.run(
            args, cwd=cwd, env=env, timeout=timeout, capture_output=True, text=True
        )
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(args, 124, "", "timed out")


def failures(script, copy):
    """Names of failing tests, and whether the tests ran at all."""
    result = sh([str(script)], copy)
    text = result.stdout + result.stderr
    failed = set(re.findall(r"^(?:FAILED|FAIL:|ERROR:?) +(\S+)", text, re.M))
    ran = re.search(r"\d+ passed|^Ran \d+ tests", text, re.M) is not None
    return failed, ran


def find_order(codling, repo, task):
    found = sh([codling, "next", "--json", "--kind", task["kind"], "--count", "50"], repo)
    for order in json.loads(found.stdout)["work_orders"]:
        if order["name"] == task["name"] and order["path"] == task["path"]:
            return order
    raise SystemExit(f"no work order for {task['name']}")


def run(task, arm, args):
    work = args.results.resolve() / f"{task['id']}-{arm}"
    copy = work / "repo"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    sh(["git", "clone", "-q", "--shared", str(Path(task["repo"]).resolve()), str(copy)], work)
    if "commit" in task:
        sh(["git", "checkout", "-q", task["commit"]], copy)
    start = sh(["git", "rev-parse", "HEAD"], copy).stdout.strip()

    script = work / "run-tests"
    script.write_text(f"#!/bin/sh\ncd {copy} && {task['test']}\n")
    script.chmod(0o755)
    known, ran = failures(script, copy)
    if not ran:
        raise SystemExit(f"{task['id']}: the tests do not run")

    order = find_order(args.codling, copy, task)
    if args.dry_run:
        print(f"{task['id']}-{arm}: ready", flush=True)
        return None
    prompt = (GUIDED if arm == "guided" else PLAIN).format(
        test=script, codling=args.codling, order=json.dumps(order, indent=2),
        name=task["name"], path=task["path"], line=order["line"],
    )
    allowed = ["Read", "Edit", "Write", "Glob", "Grep", f"Bash({script})", "Bash(git diff:*)"]
    if arm == "guided":
        allowed.append(f"Bash({args.codling} check:*)")
    began = time.time()
    agent = sh(
        [
            "claude", "-p", prompt, "--model", args.model, "--output-format", "json",
            "--setting-sources", "", "--strict-mcp-config", "--no-session-persistence",
            "--max-budget-usd", str(args.budget), "--tools", "Read,Edit,Write,Glob,Grep,Bash",
            "--allowedTools", *allowed,
        ],
        copy,
        timeout=args.timeout,
    )
    seconds = round(time.time() - began)
    (work / "agent.json").write_text(agent.stdout or agent.stderr)
    try:
        report = json.loads(agent.stdout)
    except ValueError:
        report = {}

    (work / "changes.diff").write_text(sh(["git", "diff", start], copy).stdout)
    check = json.loads(sh([args.codling, "check", "--json", "--base", start], copy).stdout)
    # Judge with the original tests, whatever the agent did to them.
    tests = task.get("tests", "tests")
    touched_tests = sh(["git", "diff", "--name-only", start, "--", tests], copy).stdout.split()
    sh(["git", "checkout", "-q", start, "--", tests], copy)
    failed, ran = failures(script, copy)

    total = lambda debt: sum(debt.values())
    target = [
        c for c in check["better"] + check["worse"]
        if c["kind"] == task["kind"] and (c["path"], c["name"]) == (task["path"], task["name"])
    ]
    result = {
        "task": task["id"],
        "arm": arm,
        "tests_pass": ran and not failed - known,
        "broke": sorted(failed - known)[:10],
        "debt_before": order["debt"],
        "removed": total(check["debt_before"]) - total(check["debt_after"]),
        "added": sum(c["after"] - c["before"] for c in check["worse"]),
        "target_after": target[0]["after"] if target else None,
        "changed_tests": touched_tests,
        "turns": report.get("num_turns"),
        "dollars": round(report.get("total_cost_usd", 0), 3),
        "seconds": seconds,
        "ended": report.get("subtype", "no report"),
    }
    (work / "result.json").write_text(json.dumps(result, indent=2))
    print(json.dumps(result), flush=True)
    return result


def table(results):
    print(f"\n{'task':24}{'arm':8}{'tests':>7}{'debt':>8}{'removed':>9}{'added':>7}"
          f"{'turns':>7}{'$':>7}{'sec':>6}")
    for r in sorted(results, key=lambda r: (r["task"], r["arm"])):
        limits = lambda key: f"{r[key] / 1000:.2f}"
        print(f"{r['task']:24}{r['arm']:8}{'pass' if r['tests_pass'] else 'BROKE':>7}"
              f"{limits('debt_before'):>8}{limits('removed'):>9}{limits('added'):>7}"
              f"{r['turns'] or 0:>7}{r['dollars']:>7.2f}{r['seconds']:>6}")
    for arm in ("plain", "guided"):
        some = [r for r in results if r["arm"] == arm]
        if not some:
            continue
        good = [r for r in some if r["tests_pass"] and r["removed"] > 0]
        share = sum(r["removed"] for r in some) / sum(r["debt_before"] for r in some)
        print(f"\n{arm}: {len(good)} of {len(some)} left less debt and passed the tests, "
              f"{share:.0%} of the target debt removed, "
              f"${sum(r['dollars'] for r in some):.2f} in total", end="")
    print()


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("tasks", type=Path)
    parser.add_argument("results", type=Path)
    parser.add_argument("--codling", default="codling")
    parser.add_argument("--model", default="sonnet")
    parser.add_argument("--budget", type=float, default=1.5)
    parser.add_argument("--timeout", type=int, default=1500)
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--only", help="run only tasks whose id contains this")
    parser.add_argument("--dry-run", action="store_true", help="check the setup, start no agents")
    parser.add_argument("--table", action="store_true", help="only show finished results")
    args = parser.parse_args()
    if args.table:
        table([json.loads(p.read_text()) for p in sorted(args.results.glob("*/result.json"))])
        return
    if "/" in args.codling:
        args.codling = str(Path(args.codling).resolve())
    tasks = [t for t in json.loads(args.tasks.read_text()) if (args.only or "") in t["id"]]
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        jobs = [pool.submit(run, t, arm, args) for t in tasks for arm in ("plain", "guided")]
        results = [job.result() for job in jobs]
    if not args.dry_run:
        table(results)


if __name__ == "__main__":
    main()

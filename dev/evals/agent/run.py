#!/usr/bin/env python3
"""Do Codling's work orders help a coding agent?

Every task runs twice on its own copy of the repo with the same target. The
`guided` agent gets the work order and can run `codling check`. The `plain` agent
is only told what to refactor. Afterwards the project's original tests decide
whether it still works, and Codling measures the debt.

    python3 dev/evals/agent/run.py dev/evals/agent/tasks.json results/ --codling target/release/codling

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
import urllib.request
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


ARMS = {"plain": PLAIN, "guided": GUIDED}
TOOLS = ["Read", "Edit", "Write", "Glob", "Grep"]


def sh(args, cwd, timeout=900):
    try:
        return subprocess.run(args, cwd=cwd, timeout=timeout, capture_output=True, text=True)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(args, 124, "", "timed out")


class Workspace:
    """A fresh copy of a task's repo, and a script that runs its tests."""

    def __init__(self, task, directory):
        self.task = task
        self.directory = directory
        self.repo = directory / "repo"
        self.test_script = directory / "run-tests"
        shutil.rmtree(directory, ignore_errors=True)
        directory.mkdir(parents=True)
        source = str(Path(task["repo"]).resolve())
        sh(["git", "clone", "-q", "--shared", source, str(self.repo)], directory)
        if "commit" in task:
            self.git("checkout", "-q", task["commit"])
        self.start = self.git("rev-parse", "HEAD").strip()
        self.test_script.write_text(f"#!/bin/sh\ncd {self.repo} && {task['test']}\n")
        self.test_script.chmod(0o755)

    def git(self, *args):
        return sh(["git", *args], self.repo).stdout

    def failing_tests(self):
        """Names of failing tests, or None if the tests did not run."""
        result = sh([str(self.test_script)], self.repo)
        output = result.stdout + result.stderr
        if not re.search(r"\d+ passed|^Ran \d+ tests", output, re.M):
            return None
        return set(re.findall(r"^(?:FAILED|FAIL:|ERROR:?) +(\S+)", output, re.M))

    def restore_tests(self):
        """Puts the original tests back, and returns the ones that had changed."""
        changed = self.git("diff", "--name-only", self.start, "--", self.task["tests"])
        self.git("checkout", "-q", self.start, "--", self.task["tests"])
        return changed.split()


def is_target(task, found):
    return (found["path"], found["name"]) == (task["path"], task["name"])


def find_order(codling, workspace):
    task = workspace.task
    command = [codling, "next", "--json", "--kind", task["kind"], "--count", "50"]
    orders = json.loads(sh(command, workspace.repo).stdout)["work_orders"]
    for order in orders:
        if is_target(task, order):
            return order
    raise SystemExit(f"no work order for {task['name']}")


def run_agent(workspace, arm, order, args):
    """Returns the agent's own report, which is empty if it did not finish."""
    test = str(workspace.test_script)
    prompt = ARMS[arm].format(
        test=test, codling=args.codling, order=json.dumps(order, indent=2),
        name=order["name"], path=order["path"], line=order["line"],
    )
    allowed = [*TOOLS, f"Bash({test})", "Bash(git diff:*)"]
    if arm == "guided":
        allowed.append(f"Bash({args.codling} check:*)")
    command = [
        "claude", "-p", prompt, "--model", args.model, "--output-format", "json",
        "--setting-sources", "", "--strict-mcp-config", "--no-session-persistence",
        "--max-budget-usd", str(args.budget), "--tools", ",".join([*TOOLS, "Bash"]),
        "--allowedTools", *allowed,
    ]
    agent = sh(command, workspace.repo, timeout=args.timeout)
    (workspace.directory / "agent.json").write_text(agent.stdout or agent.stderr)
    try:
        return json.loads(agent.stdout)
    except ValueError:
        return {}


def measure_debt(workspace, args):
    """What the agent's changes did to the debt, according to Codling."""
    command = [args.codling, "check", "--json", "--base", workspace.start]
    check = json.loads(sh(command, workspace.repo).stdout)
    before, after = (sum(check[key].values()) for key in ("debt_before", "debt_after"))
    target = [
        change["after"] for change in check["better"] + check["worse"]
        if change["kind"] == workspace.task["kind"] and is_target(workspace.task, change)
    ]
    return {
        "removed": before - after,
        "added": sum(change["after"] - change["before"] for change in check["worse"]),
        "target_after": target[0] if target else None,
    }


def run(task, arm, args):
    name = f"{task['id']}-{arm}"
    workspace = Workspace(task, args.results.resolve() / name)
    failed_before = workspace.failing_tests()
    if failed_before is None:
        raise SystemExit(f"{task['id']}: the tests do not run")
    order = find_order(args.codling, workspace)
    if args.dry_run:
        print(f"{name}: ready", flush=True)
        return None

    began = time.time()
    report = run_agent(workspace, arm, order, args)
    seconds = round(time.time() - began)
    (workspace.directory / "changes.diff").write_text(workspace.git("diff", workspace.start))
    debt = measure_debt(workspace, args)
    # Judge with the original tests, whatever the agent did to them.
    changed_tests = workspace.restore_tests()
    failed_after = workspace.failing_tests()
    broke = sorted((failed_after or set()) - failed_before)
    result = {
        "task": task["id"],
        "arm": arm,
        "tests_pass": failed_after is not None and not broke,
        "broke": broke[:10],
        "debt_before": order["debt"],
        **debt,
        "changed_tests": changed_tests,
        "turns": report.get("num_turns"),
        "dollars": round(report.get("total_cost_usd", 0), 3),
        "seconds": seconds,
        "ended": report.get("subtype", "no report"),
    }
    (workspace.directory / "result.json").write_text(json.dumps(result, indent=2))
    print(json.dumps(result), flush=True)
    send_event(result)
    return result


def send_event(result):
    """Records a result on the development platform, if there is one."""
    endpoint = os.environ.get("CODLING_OTLP_ENDPOINT")
    if not endpoint:
        return
    facts = {
        "codling.commit": os.environ.get("CODLING_COMMIT", ""),
        "codling.task": result["task"],
        "codling.arm": result["arm"],
        "codling.tests": "passed" if result["tests_pass"] else "failed",
        "codling.removed_share": result["removed"] / result["debt_before"],
        "codling.debt_added": result["added"] / 1000,
        "codling.agent.cost_usd": result["dollars"],
        "codling.agent.seconds": float(result["seconds"]),
    }
    attributes = [
        {"key": key, "value": {"doubleValue" if isinstance(value, float) else "stringValue": value}}
        for key, value in facts.items()
    ]
    record = {
        "timeUnixNano": str(time.time_ns()),
        "body": {"stringValue": "codling.eval.agent"},
        "attributes": attributes,
    }
    service = {"key": "service.name", "value": {"stringValue": "codling"}}
    logs = {"resource": {"attributes": [service]}, "scopeLogs": [{"logRecords": [record]}]}
    request = urllib.request.Request(
        f"{endpoint}/v1/logs",
        json.dumps({"resourceLogs": [logs]}).encode(),
        {"Content-Type": "application/json"},
    )
    try:
        urllib.request.urlopen(request, timeout=5)
    except OSError as problem:
        print(f"cannot record {result['task']}: {problem}", flush=True)


def print_table(results):
    print(f"\n{'task':24}{'arm':8}{'tests':>7}{'debt':>8}{'removed':>9}{'added':>7}"
          f"{'turns':>7}{'$':>7}{'sec':>6}")
    for r in sorted(results, key=lambda r: (r["task"], r["arm"])):
        debt, removed, added = (r[key] / 1000 for key in ("debt_before", "removed", "added"))
        tests = "pass" if r["tests_pass"] else "BROKE"
        print(f"{r['task']:24}{r['arm']:8}{tests:>7}{debt:>8.2f}{removed:>9.2f}{added:>7.2f}"
              f"{r['turns'] or 0:>7}{r['dollars']:>7.2f}{r['seconds']:>6}")
    for arm in ARMS:
        print_summary(arm, [r for r in results if r["arm"] == arm])


def print_summary(arm, results):
    if not results:
        return
    good = [r for r in results if r["tests_pass"] and r["removed"] > 0]
    share = sum(r["removed"] for r in results) / sum(r["debt_before"] for r in results)
    dollars = sum(r["dollars"] for r in results)
    print(f"\n{arm}: {len(good)} of {len(results)} left less debt and passed the tests, "
          f"{share:.0%} of the target debt removed, ${dollars:.2f} in total")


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
        finished = sorted(args.results.glob("*/result.json"))
        print_table([json.loads(path.read_text()) for path in finished])
        return
    if "/" in args.codling:
        args.codling = str(Path(args.codling).resolve())
    tasks = [t for t in json.loads(args.tasks.read_text()) if (args.only or "") in t["id"]]
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        jobs = [pool.submit(run, t, arm, args) for t in tasks for arm in ARMS]
        results = [job.result() for job in jobs]
    if not args.dry_run:
        print_table(results)


if __name__ == "__main__":
    main()

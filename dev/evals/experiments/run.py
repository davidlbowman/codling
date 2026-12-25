#!/usr/bin/env python3
"""Gives agents the same tasks in different versions of a codebase.

    run.py EXPERIMENT [--times 5] [--models claude-sonnet-5-6 ...] [--at-once 6]
    run.py EXPERIMENT --rehearse CMD     with CMD instead of real agents, for free
    run.py EXPERIMENT --report           everything so far

An experiment is a directory with one repo for each version, `tasks/*.md`,
`check.py TASK REPO`, `setup.sh`, `test.sh` and `places.sh`. Real agents use the
Claude subscription. Each gets its own copy and can touch nothing else, see box.sh.
Starting one again only runs what is missing of --times. Results are added to
`results.jsonl`, and what the agents did stays in `runs/`.
"""

import argparse
import fcntl
import itertools
import json
import os
import random
import shutil
import statistics
import subprocess
import sys
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from threading import Lock

HERE = Path(__file__).resolve().parent
WORK = Path.home() / ".cache/codling-work"
TOOLS = ["Bash", "Read", "Edit", "Write", "Glob", "Grep"]
RULES = """
Work in this repo until it is done. Everything you need is installed, and there is no \
need to go online. These work here: {commands}. Do not commit.
"""
ME = ["-c", "user.name=dev", "-c", "user.email=dev@localhost", "-c", "commit.gpgsign=false"]
PRINTING = Lock()


def box(repo, *command, checks=None, timeout=1800):
    env = os.environ | ({"CHECKS": str(checks)} if checks else {})
    for _ in range(5):
        done = subprocess.run(
            [str(HERE / "box.sh"), str(repo), *command], env=env, timeout=timeout,
            stdin=subprocess.DEVNULL, capture_output=True, text=True,
        )
        # Claude replaces its settings now and then, just when a box wants them.
        # Then nothing has started yet.
        if not done.stderr.startswith("bwrap: Can't bind mount"):
            break
        time.sleep(1)
    return done


def must(done, what):
    if done.returncode:
        raise RuntimeError(f"{what} failed\n{(done.stdout + done.stderr)[-3000:]}")
    return done.stdout


def versions_of(experiment):
    return sorted(d.name for d in experiment.iterdir() if (d / ".git").exists())


def prepare(experiment, version):
    """Built once, and copied for each run."""
    ready = WORK / "ready" / f"{experiment.name}-{version}"
    shutil.rmtree(ready, ignore_errors=True)
    shutil.copytree(experiment / version, ready, symlinks=True)
    must(box(ready, "bash", "/srv/checks/setup.sh", checks=experiment), f"setting up {version}")
    dirty = subprocess.run(["git", "status", "--porcelain"], cwd=ready, capture_output=True, text=True)
    if dirty.stdout:
        raise RuntimeError(f"setting up {version} changes files: {dirty.stdout[:500]}")
    return ready


def places(experiment, repo):
    found = must(box(repo, "bash", "/srv/checks/places.sh", checks=experiment), "counting places")
    return [int(n) for n in found.split()]


def start_agent(args, model, prompt, repo, keep):
    if args.rehearse:
        must(box(repo, "sh", "-c", args.rehearse), "the pretend agent")
        return {}
    done = box(
        repo, "claude", "-p", prompt, "--model", model, "--output-format", "stream-json",
        "--verbose", "--setting-sources", "project", "--strict-mcp-config",
        "--no-session-persistence", "--tools", ",".join(TOOLS), "--allowedTools", *TOOLS,
        timeout=args.minutes * 60,
    )
    keep.write_text(done.stdout + done.stderr)
    for line in reversed(done.stdout.splitlines()):
        event = json.loads(line)
        if event.get("type") == "result":
            return event
    return {}


def is_test(path):
    """Has tests in it. Rust keeps those of a crate in `tests`, next to nothing else."""
    name = path.rsplit("/", 1)[-1]
    if name.endswith(".rs"):
        return "/tests/" in f"/{path}"
    return ".test." in name or name.startswith("test_")


def judge(experiment, task, repo):
    """No agent and no person has a say in this."""
    check = box(repo, "python3", "/srv/checks/check.py", task, "/srv/app", checks=experiment)
    problems = json.loads(check.stdout) if check.returncode == 0 else [f"check: {check.stderr[-500:]}"]
    # The tests as they were, whatever happened to them. Fixtures stay as the agent
    # left them, because they have to fit data that it may have given a new field.
    tracked = subprocess.run(["git", "ls-tree", "-r", "--name-only", "HEAD"], cwd=repo, capture_output=True, text=True).stdout.split("\n")
    tests = [f for f in tracked if is_test(f)]
    if tests:
        subprocess.run(["git", "checkout", "-q", "HEAD", "--", *tests], cwd=repo, check=True)
    added = subprocess.run(["git", "diff", "--name-only", "--diff-filter=A", "HEAD"], cwd=repo, capture_output=True, text=True)
    for name in filter(is_test, added.stdout.splitlines()):
        (repo / name).unlink(missing_ok=True)
    passes = box(repo, "bash", "/srv/checks/test.sh", checks=experiment).returncode == 0
    return problems, passes


def run(args, experiment, ready, name, task, version, model):
    here = WORK / "runs" / name
    repo = here / "app"
    kept = experiment / ("rehearsals" if args.rehearse else "runs") / name
    kept.mkdir(parents=True)
    here.mkdir(parents=True)
    subprocess.run(["cp", "-a", str(ready[version]), str(repo)], check=True)
    try:
        before = places(experiment, repo)
        commands = (experiment / "commands.txt").read_text().strip().splitlines()
        rules = RULES.format(commands=", ".join(f"`{c}`" for c in commands))
        prompt = (experiment / "tasks" / f"{task}.md").read_text() + rules
        started = time.monotonic()
        agent = start_agent(args, model, prompt, repo, kept / "agent.jsonl")
        seconds = time.monotonic() - started
        subprocess.run(["git", "add", "-A", "--intent-to-add"], cwd=repo, check=True)
        diff = subprocess.run(["git", "diff", "HEAD"], cwd=repo, capture_output=True, text=True).stdout
        files = subprocess.run(["git", "diff", "HEAD", "--name-only"], cwd=repo, capture_output=True, text=True)
        (kept / "changes.diff").write_text(diff)
        after = places(experiment, repo)
        problems, tests = judge(experiment, task, repo)
    finally:
        shutil.rmtree(here, ignore_errors=True)
    usage = agent.get("usage", {})
    result = {
        "run": name, "task": task, "version": version, "model": model,
        "finished": bool(args.rehearse) or agent.get("subtype") == "success" and not agent.get("is_error"),
        "passed": tests and not problems, "tests": tests, "problems": problems,
        "price": agent.get("total_cost_usd"), "written": usage.get("output_tokens"),
        "steps": agent.get("num_turns"),
        "seconds": round(seconds), "files": len(files.stdout.splitlines()),
        "places": [a - b for a, b in zip(after, before)],
        "denied": len(agent.get("permission_denials", [])),
    }
    with PRINTING:
        if not args.rehearse:
            with (experiment / "results.jsonl").open("a") as results:
                results.write(json.dumps(result) + "\n")
        print(f"{name} {'passed' if result['passed'] else 'FAILED ' + str(problems)[:200]}", flush=True)
    return result


def report(results):
    keys = ["price", "written", "steps", "seconds", "files"]
    print("\n" + " ".join(f"{k:>12}" for k in ["model", "task", "version", "passed", *keys, "places"]))
    groups = sorted({(r["model"], r["task"], r["version"]) for r in results})
    for group in groups:
        mine = [r for r in results if (r["model"], r["task"], r["version"]) == group and r["finished"]]
        if not mine:
            continue
        middle = [[r[k] for r in mine if r[k] is not None] for k in keys]
        shown = [f"{statistics.median(m):.2f}".rstrip("0").rstrip(".") if m else "-" for m in middle]
        passed = f"{sum(r['passed'] for r in mine)}/{len(mine)}"
        changed = "/".join(f"{statistics.mean(p):+.1f}" for p in zip(*(r["places"] for r in mine)))
        model, task, version = group
        cells = [model.removeprefix("claude-")[:12], task[:12], version[:12], passed, *shown, changed]
        print(" ".join(f"{c:>12}" for c in cells))


def main():
    parser = argparse.ArgumentParser(usage=__doc__)
    parser.add_argument("experiment", type=Path)
    parser.add_argument("--times", type=int, default=5)
    parser.add_argument("--models", nargs="+", default=["claude-sonnet-5-6"])
    parser.add_argument("--versions", nargs="+")
    parser.add_argument("--tasks", nargs="+")
    parser.add_argument("--at-once", type=int, default=6)
    parser.add_argument("--minutes", type=int, default=25, help="the most that one run may take")
    parser.add_argument("--rehearse")
    parser.add_argument("--report", action="store_true")
    args = parser.parse_args()
    experiment = args.experiment.resolve()
    if args.report:
        lines = (experiment / "results.jsonl").read_text().splitlines()
        return report([json.loads(line) for line in lines])
    # Two that run the same experiment would build in the same place.
    with (experiment / "lock").open("w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        run_all(args, experiment)


def short(model):
    return model.split("-")[1] if "-" in model else model


def missing(args, experiment, tasks, versions):
    """What is left of the plan. A run that started counts, however it ended."""
    started = Counter()
    if not args.rehearse and (experiment / "runs").exists():
        started.update(d.name.split("-", 2)[2] for d in (experiment / "runs").iterdir())
    runs = []
    for task, version, model in itertools.product(tasks, versions, args.models):
        left = args.times - started[f"{task}-{version}-{short(model)}"]
        runs += [(task, version, model)] * left
    return runs


def run_all(args, experiment):
    versions = args.versions or versions_of(experiment)
    tasks = args.tasks or sorted(t.stem for t in (experiment / "tasks").glob("*.md"))
    runs = missing(args, experiment, tasks, versions)
    if not runs:
        print("nothing is left to run")
        return
    with ThreadPoolExecutor(len(versions)) as pool:
        ready = dict(zip(versions, pool.map(lambda v: prepare(experiment, v), versions)))
    # In a random order, so that a slow hour does not hit one version.
    random.shuffle(runs)
    stamp = time.strftime("%d%H%M%S")
    results, broken = [], 0
    with ThreadPoolExecutor(args.at_once) as pool:
        jobs = [
            pool.submit(run, args, experiment, ready, f"{stamp}-{i:03}-{t}-{v}-{short(m)}", t, v, m)
            for i, (t, v, m) in enumerate(runs)
        ]
        for job in jobs:
            try:
                results.append(job.result())
            except Exception as error:  # One bad run should not end all others.
                broken += 1
                print(f"a run broke: {error!r}"[:600], file=sys.stderr, flush=True)
    report(results)
    print(f"{broken} runs broke and are missing" if broken else "no run is missing")


if __name__ == "__main__":
    main()

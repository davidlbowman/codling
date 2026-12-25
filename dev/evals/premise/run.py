#!/usr/bin/env python3
"""Do coding agents do better in code that does one job one way? See README.md.

    run.py --plan                 what would run
    run.py --rehearse CMD         everything, with CMD instead of real agents
    run.py                        the real thing, which uses the Claude subscription
    run.py --report DIRECTORY     the results of earlier runs

Agents work on copies in ~/.cache/codling-premise/runs. They cannot see which
version they got, the hidden checks, or that this is an experiment.
"""

import argparse
import json
import os
import random
import shutil
import statistics
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
START = "fca8492"
VERSIONS = ["one-way", "mixed"]
TASKS = ["locks", "log", "dirty"]
# They say how to organize code, and only the code itself should.
LEFT_OUT = ["CLAUDE.md", "README.md", "codling", "codling.toml", "docs", "dev/evals/ladder", "dev/evals/lab"]
RULES = """
Work in this repo until it is done. `cargo build`, `cargo test --workspace` and \
`cargo clippy --workspace --all-targets` work here. Do not commit.
"""
TOOLS = ["Read", "Edit", "Write", "Glob", "Grep"]
COMMANDS = ["cargo", "git status", "git diff", "git log", "git show", "ls", "cat", "grep", "rg",
            "sed", "head", "tail", "find", "wc", "mkdir", "target/debug/codling"]
ME = ["-c", "user.name=dev", "-c", "user.email=dev@localhost", "-c", "commit.gpgsign=false"]


def sh(args, cwd, env=None, check=True, timeout=1800):
    done = subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout)
    if check and done.returncode:
        sys.exit(f"{args} failed\n{(done.stdout + done.stderr)[-3000:]}")
    return done


def prepare(version, repo):
    sh(["git", "clone", "-q", "--no-hardlinks", str(HERE.parents[2]), str(repo)], HERE)
    sh(["git", "checkout", "-q", START], repo)
    for path in LEFT_OUT:
        sh(["git", "rm", "-rq", path], repo)
    sh(["git", "apply", str(HERE / f"{version}.patch")], repo)
    # One commit, so that nobody can look up how it was before.
    shutil.rmtree(repo / ".git")
    sh(["git", "init", "-q", "-b", "main"], repo)
    sh(["git", "add", "-A"], repo)
    sh(["git", *ME, "commit", "-qm", "Start"], repo)
    # Both start from a finished build, so that time is not spent on compiling.
    sh(["cargo", "test", "--workspace", "--no-run", "-q"], repo)
    sh(["cargo", "clippy", "--workspace", "--all-targets", "-q"], repo)


def start_agent(args, task, repo, env):
    prompt = (HERE / "tasks" / f"{task}.md").read_text() + RULES
    if args.rehearse:
        return {"rehearsed": sh(["sh", "-c", args.rehearse], repo, env).stdout}
    allowed = TOOLS + [f"Bash({command}:*)" for command in COMMANDS]
    command = [
        "claude", "-p", prompt, "--model", args.model, "--output-format", "json",
        "--setting-sources", "", "--strict-mcp-config", "--no-session-persistence",
        "--tools", ",".join([*TOOLS, "Bash"]), "--allowedTools", *allowed,
    ]
    try:
        return json.loads(sh(command, repo, env, check=False, timeout=args.minutes * 60).stdout)
    except (ValueError, subprocess.TimeoutExpired) as error:
        return {"problem": repr(error)}


def git_places(repo):
    found = sh(["grep", "-rhoF", 'Command::new("git")', "crates/core/src", "crates/cli/src"], repo, check=False)
    return len(found.stdout.splitlines())


def judge(task, repo, env):
    sh(["git", "add", "-A", "--intent-to-add"], repo)
    changes = sh(["git", "diff", "HEAD"], repo).stdout
    files = sh(["git", "diff", "HEAD", "--name-only"], repo).stdout.splitlines()
    result = {"files": len([f for f in files if "/src/" in f]), "git_places": git_places(repo)}
    built = sh(["cargo", "build", "-q", "-p", "codling"], repo, env, check=False)
    if built.returncode:
        return changes, result | {"problems": ["it does not compile"], "tests": False}
    check = sh([sys.executable, str(HERE / "check.py"), task, "target/debug/codling"], repo, env)
    # The tests as they were, whatever happened to them.
    sh(["git", "checkout", "-q", "HEAD", "--", "crates/cli/tests", "crates/core/tests"], repo)
    tests = sh(["cargo", "test", "--workspace", "-q"], repo, env, check=False)
    return changes, result | {"problems": json.loads(check.stdout), "tests": tests.returncode == 0}


def run(args, directory, number, task, version):
    here = directory / f"{number:02}"
    repo = here / "codling"
    here.mkdir(parents=True)
    prepare(version, repo)
    blocked = here / "bin"
    blocked.mkdir()
    for program in ["codling", "gh", "docker", "ssh"]:
        (blocked / program).write_text("#!/bin/sh\necho not available >&2\nexit 1\n")
        (blocked / program).chmod(0o755)
    env = os.environ | {"PATH": f"{blocked}:{os.environ['PATH']}"}
    places = git_places(repo)
    started = time.monotonic()
    agent = start_agent(args, task, repo, env)
    seconds = time.monotonic() - started
    changes, result = judge(task, repo, env)
    usage = agent.get("usage", {})
    result |= {
        "task": task, "version": version, "seconds": round(seconds),
        "turns": agent.get("num_turns"), "written": usage.get("output_tokens"),
        "read": sum(v for k, v in usage.items() if "input_tokens" in k and isinstance(v, int)),
        "new_git_places": result.pop("git_places") - places,
        "passed": result["tests"] and not result["problems"],
    }
    (here / "agent.json").write_text(json.dumps(agent, indent=1))
    (here / "changes.diff").write_text(changes)
    (here / "result.json").write_text(json.dumps(result, indent=1))
    shutil.rmtree(repo / "target")
    print(f"{number:02} {task} {version}: {'passed' if result['passed'] else 'FAILED'}", flush=True)
    return result


def report(results):
    keys = ["seconds", "turns", "written", "read", "files", "new_git_places"]
    print("\n" + " ".join(f"{k:>14}" for k in ["task", "version", "passed", *keys]))
    for task in TASKS:
        for version in VERSIONS:
            mine = [r for r in results if (r["task"], r["version"]) == (task, version)]
            if not mine:
                continue
            middle = [[r[k] for r in mine if r[k] is not None] for k in keys]
            shown = [f"{statistics.median(m):.0f}" if m else "-" for m in middle]
            passed = f"{sum(r['passed'] for r in mine)}/{len(mine)}"
            print(" ".join(f"{c:>14}" for c in [task, version, passed, *shown]))
    for result in results:
        for problem in result["problems"]:
            print(f"  {result['task']} {result['version']}: {problem}")


def main():
    parser = argparse.ArgumentParser(usage=__doc__)
    parser.add_argument("--plan", action="store_true")
    parser.add_argument("--rehearse")
    parser.add_argument("--report", type=Path)
    parser.add_argument("--model", default="claude-sonnet-5-6")
    parser.add_argument("--times", type=int, default=2)
    parser.add_argument("--at-once", type=int, default=2)
    parser.add_argument("--minutes", type=int, default=30, help="the most that one run may take")
    args = parser.parse_args()
    if args.report:
        return report([json.loads(f.read_text()) for f in sorted(args.report.glob("*/result.json"))])
    runs = [(t, v) for t in TASKS for v in VERSIONS] * args.times
    # In a random order, so that a slow hour does not hit one version.
    random.Random(0).shuffle(runs)
    if args.plan:
        return print(f"{len(runs)} runs with {args.model}\n" + "\n".join(f"{t} {v}" for t, v in runs))
    directory = Path.home() / ".cache/codling-premise/runs" / time.strftime("%Y%m%d-%H%M%S")
    print(directory)
    with ThreadPoolExecutor(args.at_once) as pool:
        jobs = [pool.submit(run, args, directory, i, *r) for i, r in enumerate(runs)]
        report([job.result() for job in jobs])


if __name__ == "__main__":
    main()

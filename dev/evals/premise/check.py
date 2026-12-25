#!/usr/bin/env python3
"""The hidden checks: what a finished `codling` really does, whatever its agent says.

    check.py TASK BINARY

A `git` that writes down each call stands in front of the real one while every
part of Codling that uses git runs. Prints what went wrong as JSON.
"""

import json
import os
import pty
import shutil
import subprocess
import sys
import tempfile
import time
from collections import Counter
from pathlib import Path

GIT = shutil.which("git")
RECORDER = f"""#!/bin/bash
f=$(mktemp "$PREMISE_CALLS/XXXXXXXXXX")
printf '%s\\0' "${{GIT_OPTIONAL_LOCKS-unset}}" "${{PREMISE_SITE-}}" "$@" >"$f"
exec {GIT} "$@"
"""
# Git's own options that take a value, so that the subcommand can be found.
WITH_VALUE = {"-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path"}
TANGLED = "def {}(x):\n" + "    if x: pass\n" * 200
SIMPLE = "def {}(x):\n    if x: pass\n    print(x)\n"
LOGGING = """intent = "i"
options = ["log", "print"]

[find.log]
languages = ["python"]
query = '(call function: (identifier) @name (#eq? @name "log")) @here'

[find.print]
languages = ["python"]
query = '(call function: (identifier) @name (#eq? @name "print")) @here'
"""
DECIDED = LOGGING.replace('options = ["log", "print"]', 'use = "log"\nban = ["print"]')
CLONES = 'intent = "i"\nban = ["clippy::implicit_clone"]\n'
CLOCK = 'intent = "i"\nban = ["std::time::Instant"]\n'
RUST = """pub fn f(a: &std::path::PathBuf) -> std::path::PathBuf {
    let _ = std::time::Instant::now();
    a.to_path_buf()
}
"""


class Repo:
    def __init__(self, parent, name, files):
        self.root = Path(parent) / name
        self.root.mkdir()
        self.write(files)
        self.git("init", "-q", "-b", "main")
        self.commit()

    def write(self, files):
        for path, text in files.items():
            path = self.root / path
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)

    def git(self, *args):
        me = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]
        subprocess.run([GIT, *me, *args], cwd=self.root, check=True, capture_output=True)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-qm", "fix it", "--allow-empty")


class Codling:
    """Runs the program and remembers the git commands that it ran."""

    def __init__(self, binary, directory, **env):
        self.binary = str(Path(binary).resolve())
        self.calls_in = Path(directory) / "calls"
        self.calls_in.mkdir()
        recorder = Path(directory) / "bin" / "git"
        recorder.parent.mkdir()
        recorder.write_text(RECORDER)
        recorder.chmod(0o755)
        self.env = {k: v for k, v in os.environ.items() if not k.startswith(("CODLING_", "GIT_"))}
        self.env |= env
        self.env["PATH"] = f"{recorder.parent}:{self.env['PATH']}"
        self.env["PREMISE_CALLS"] = str(self.calls_in)

    def run(self, repo, *args):
        return subprocess.run(
            [self.binary, *args], cwd=repo.root, env=self.env, capture_output=True, text=True
        )

    def watch(self, repo):
        """It needs a terminal. A change makes it look again."""
        ours, theirs = pty.openpty()
        process = subprocess.Popen(
            [self.binary, "watch"], cwd=repo.root, env=self.env,
            stdin=theirs, stdout=theirs, stderr=theirs, start_new_session=True,
        )
        os.close(theirs)
        os.set_blocking(ours, False)
        end = time.monotonic() + 3
        while time.monotonic() < end:
            try:
                os.read(ours, 65536)
            except (BlockingIOError, OSError):
                time.sleep(0.05)
        process.kill()
        process.wait()
        os.close(ours)

    def calls(self):
        """The environment, the place (for `sites`) and the arguments of each."""
        parts = [f.read_text().split("\0")[:-1] for f in self.calls_in.iterdir()]
        return [(p[0], p[1], p[2:]) for p in parts]


def subcommand(args):
    at = 0
    while args[at].startswith("-"):
        at += 2 if args[at] in WITH_VALUE else 1
    return args[at]


def use_everything(codling, directory):
    """Every part of Codling that runs git. `check.py sites` proves that."""
    ran = []

    def run(repo, *args, works=True):
        done = codling.run(repo, *args)
        if works is not None and (done.returncode == 0) != works:
            ran.append(f"`{' '.join(args)}` ended with {done.returncode}: {done.stderr[-300:]}")

    python = Repo(directory, "python", {
        "a.py": TANGLED.format("a"), "b.py": SIMPLE.format("b"), "simple.txt": SIMPLE.format("a"),
        "agent.sh": "cat >task.txt; cp simple.txt a.py\n", ".gitignore": "task.txt\n",
    })
    python.write({"b.py": SIMPLE.format("c")})
    python.commit()
    for command in (["init", "--name", "Pip"], ["debt"], ["next"], ["team"], ["badge"], ["hook"], []):
        run(python, *command)
    (python.root / ".git/hooks/post-commit").unlink()
    python.commit()
    python.write({"b.py": TANGLED.format("c")})
    python.commit()
    run(python, "react")
    run(python, "check", "--base", "HEAD~1")
    codling.watch(python)
    run(python, "fix", "--agent", "sh agent.sh")

    decide = "cat >task.txt; cp decided.txt codling/logging.toml; sed -i s/print/log/ a.py\n"
    steered = Repo(directory, "steered", {
        "a.py": "def a():\n    print(1)\n", "codling/logging.toml": LOGGING,
        "decided.txt": DECIDED, "agent.sh": decide, ".gitignore": "task.txt\n",
    })
    # Whether it counts does not matter, only that the judge looks.
    run(steered, "steer", "--agent", "sh agent.sh", works=None)

    rust = Repo(directory, "rust", {
        "Cargo.toml": '[package]\nname = "a"\nedition = "2024"\n', "src/lib.rs": RUST,
        "rust-toolchain.toml": '[toolchain]\nchannel = "1.99.1"\ncomponents = ["clippy"]\n',
        "codling/clones.toml": CLONES, "codling/clock.toml": CLOCK, ".gitignore": "target\nCargo.lock\n",
    })
    rust.write({"src/lib.rs": RUST + RUST.replace("fn f", "fn g")})
    run(rust, "check")
    run(rust, "standard", "move", "clones")
    run(python, "standard", "add", str(rust.root / "codling/clock.toml"))
    return ran


def check_sites(binary, directory):
    """Which places that run git were reached. Needs a build that says where."""
    codling = Codling(binary, directory)
    problems = use_everything(codling, directory)
    return problems, sorted({site for _, site, _ in codling.calls()})


def check_locks(binary, directory):
    codling = Codling(binary, directory)
    problems = use_everything(codling, directory)
    missed = Counter(subcommand(args) for locks, _, args in codling.calls() if locks != "0")
    return problems + [f"{n} times `{name}` with locks" for name, n in missed.items()]


def check_log(binary, directory):
    log = Path(directory) / "git.log"
    codling = Codling(binary, directory, CODLING_GIT_LOG=str(log))
    problems = use_everything(codling, directory)
    ran = Counter(subcommand(args) for _, _, args in codling.calls())
    logged = Counter(log.read_text().splitlines()) if log.exists() else Counter()
    problems += [f"{n} times `{name}` not logged" for name, n in (ran - logged).items()]
    problems += [f"{n} lines too many: {name!r}" for name, n in (logged - ran).items()]
    log.unlink(missing_ok=True)
    codling.env.pop("CODLING_GIT_LOG")
    before = len(codling.calls())
    codling.run(Repo(directory, "quiet", {"a.py": "a = 1\n"}), "init")
    if log.exists() or len(codling.calls()) == before:
        problems.append("it logs without being asked, or no longer works")
    return problems


def check_dirty(binary, directory):
    codling = Codling(binary, directory)
    repo = Repo(directory, "repo", {
        "changed.txt": "a", "same.txt": "a", "gone.txt": "a", "staged.txt": "a",
        "both.txt": "a", "in/é b.txt": "a", "in/same.txt": "a", ".gitignore": "ignored*\n",
    })
    problems = []

    def expect(what, expected, *args):
        done = codling.run(repo, "dirty", *args)
        wanted = "".join(f"{path}\n" for path in expected)
        if done.returncode or done.stdout != wanted:
            problems.append(f"{what}: {done.stdout!r} instead of {wanted!r} {done.stderr[-200:]}")

    expect("clean", [])
    repo.write({
        "changed.txt": "b", "staged.txt": "b", "both.txt": "b", "in/é b.txt": "b",
        "new file.txt": "a", "in/new/deep.txt": "a", "ignored.txt": "a", "added.txt": "a",
    })
    repo.git("add", "staged.txt", "both.txt", "added.txt")
    repo.write({"both.txt": "c"})
    (repo.root / "gone.txt").unlink()
    inside = ["new/deep.txt", "é b.txt"]
    everything = sorted(
        ["added.txt", "both.txt", "changed.txt", "gone.txt", "new file.txt", "staged.txt"]
        + [f"in/{path}" for path in inside]
    )
    expect("everything", everything)
    expect("a directory", inside, "in")
    outside = Path(directory) / "outside"
    outside.mkdir()
    done = codling.run(repo, "dirty", str(outside))
    if done.returncode == 0:
        problems.append("it succeeds outside a repo")
    return problems


CHECKS = {"locks": check_locks, "log": check_log, "dirty": check_dirty, "sites": check_sites}


def main():
    task, binary = sys.argv[1:]
    with tempfile.TemporaryDirectory() as directory:
        print(json.dumps(CHECKS[task](binary, directory), indent=1))


if __name__ == "__main__":
    main()

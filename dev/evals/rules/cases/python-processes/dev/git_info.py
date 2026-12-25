import subprocess
from dataclasses import dataclass


@dataclass
class Commit:
    sha: str
    author: str


def head(folder: str) -> Commit:
    text = subprocess.check_output(  #~
        ["git", "log", "-1", "--format=%H %an"],
        cwd=folder,
        text=True,
    )
    sha, author = text.strip().split(" ", 1)
    return Commit(sha, author)


def is_clean(folder: str) -> bool:
    result = subprocess.run(["git", "diff", "--quiet"], cwd=folder)  #~
    return result.returncode == 0

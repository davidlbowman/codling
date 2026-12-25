# in home
import subprocess
from pathlib import Path

ALLOWED = {"git", "gpg", "tar"}


def run(program: str, *arguments: str, folder: Path, seconds: float = 60) -> str:
    if program not in ALLOWED:
        raise PermissionError(program)
    result = subprocess.run(
        [program, *arguments],
        cwd=folder,
        timeout=seconds,
        check=True,
        capture_output=True,
        text=True,
    )
    return result.stdout

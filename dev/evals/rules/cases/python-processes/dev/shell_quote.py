import shlex
import shutil
import subprocess


class CommandFailed(Exception):
    def __init__(self, result: "subprocess.CompletedProcess[str]") -> None:
        super().__init__(f"{shlex.join(result.args)} ended with {result.returncode}")
        self.result = result


def checked(result: "subprocess.CompletedProcess[str]") -> str:
    if result.returncode != 0:
        raise CommandFailed(result)
    return result.stdout


def installed(program: str) -> bool:
    return shutil.which(program) is not None


def explain(error: subprocess.TimeoutExpired) -> str:
    return f"{error.cmd} needed more than {error.timeout} seconds"


def windows_line(arguments: list[str]) -> str:
    return subprocess.list2cmdline(arguments)

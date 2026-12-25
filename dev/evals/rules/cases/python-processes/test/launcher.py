import os
import sys
from typing import NoReturn


def restart() -> NoReturn:
    os.execv(sys.executable, [sys.executable, *sys.argv])  #~


def detach(program: str, *arguments: str) -> int:
    return os.spawnlp(os.P_NOWAIT, program, program, *arguments)  #~


def quick(program: str, *arguments: str) -> int:
    pid = os.posix_spawn(program, [program, *arguments], {})  #~
    _, status = os.waitpid(pid, 0)
    return os.waitstatus_to_exitcode(status)


def fork_worker() -> int:
    return os.fork()  #?


def parent() -> int:
    return os.getppid()

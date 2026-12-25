# in home
import asyncio
import os
import subprocess


async def stream(*command: str) -> list[str]:
    child = await asyncio.create_subprocess_exec(*command, stdout=asyncio.subprocess.PIPE)
    lines = []
    if child.stdout is not None:
        async for line in child.stdout:
            lines.append(line.decode().rstrip())
    await child.wait()
    return lines


def output(command: str) -> str:
    return subprocess.getoutput(command)


def replace(program: str) -> None:
    os.execlp(program, program)

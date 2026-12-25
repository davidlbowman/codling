import asyncio
from asyncio.subprocess import PIPE, Process
from collections.abc import Sequence


class Linter:
    def __init__(self, program: str) -> None:
        self.program = program
        self.child: Process | None = None

    async def lint(self, files: Sequence[str]) -> list[str]:
        child = await asyncio.create_subprocess_exec(self.program, *files, stdout=PIPE)  #~
        output, _ = await child.communicate()  #?
        return output.decode().splitlines()

    async def serve(self) -> None:
        self.child = (  #<
            await asyncio.create_subprocess_shell(f"{self.program} --server")  #~
        )

    async def stop(self) -> None:
        if self.child is not None:
            self.child.terminate()
            await self.child.wait()

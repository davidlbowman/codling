# needs: aiofiles, anyio
import aiofiles
import aiofiles.os
import anyio


class Inbox:
    def __init__(self, folder: anyio.Path) -> None:
        self.folder = folder

    async def store(self, name: str, chunks: list[bytes]) -> int:
        size = 0
        async with aiofiles.open(self.folder / name, "wb") as target:  #~
            for chunk in chunks:
                size += await target.write(chunk)  #?
        return size

    async def show(self, name: str) -> str:
        return await (self.folder / name).read_text()  #~

    async def reject(self, name: str) -> None:
        await aiofiles.os.remove(self.folder / name)  #~

    def label(self, name: str) -> str:
        return f"{self.folder.name}/{name}"

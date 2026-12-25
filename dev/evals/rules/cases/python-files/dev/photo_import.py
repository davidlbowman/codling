import os
import shutil
from pathlib import Path


class PhotoImport:
    def __init__(self, card: Path, library: Path) -> None:
        self.card = card
        self.library = library

    def run(self) -> int:
        count = 0
        for folder, _, names in os.walk(self.card):  #?
            for name in names:
                if name.lower().endswith((".jpg", ".raw")):
                    shutil.copy2(os.path.join(folder, name), self.library)  #~
                    count += 1
        return count

    def rename(self, old: str, new: str) -> None:
        (self.library / old).rename(self.library / new)  #~

    def clear_card(self) -> None:
        shutil.rmtree(self.card)  #~

    def discard(self, name: str) -> None:
        if (self.library / name).exists():  #?
            os.remove(self.library / name)  #~

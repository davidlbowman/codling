import os
from pathlib import Path


class Printer:
    def __init__(self, name: str) -> None:
        self.name = name

    def print_file(self, path: Path) -> bool:
        return os.system(f"lp -d {self.name} '{path}'") == 0  #~

    def queue(self) -> list[str]:
        with os.popen(f"lpstat -o {self.name}") as jobs:  #~
            return [line.split()[0] for line in jobs]

    def label(self) -> str:
        return f"{self.name} on {os.uname().nodename}"

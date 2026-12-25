# needs: python-dotenv
import os
from collections.abc import Iterator

from dotenv import dotenv_values, load_dotenv


class Switches:
    def __init__(self, path: str) -> None:
        self.defaults = dotenv_values(path)  #?
        load_dotenv(path)  #?

    def __getattr__(self, name: str) -> bool:
        match os.environ.get(name.upper()):  #~
            case "on" | "true" | "1":
                return True
            case None:
                return self.defaults.get(name.upper()) == "on"
            case _:
                return False

    def __iter__(self) -> Iterator[str]:
        yield from (key for key in os.environ if key.startswith("SWITCH_"))  #~

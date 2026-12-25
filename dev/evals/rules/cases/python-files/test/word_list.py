import mmap
import os
import shelve
from codecs import open as decode
from importlib import resources
from tempfile import NamedTemporaryFile


def words(path: str) -> set[str]:
    with decode(path, "r", "latin-1") as source:  #~
        return {line.strip() for line in source}  #?


def builtin() -> list[str]:
    return resources.files("wordlist").joinpath("words.txt").read_text().split()  #?


def count(path: str, word: bytes) -> int:
    descriptor = os.open(path, os.O_RDONLY)  #~
    with mmap.mmap(descriptor, 0, access=mmap.ACCESS_READ) as view:  #?
        return view[:].count(word)


def remember(path: str, word: str) -> None:
    with shelve.open(path) as shelf:  #~
        shelf[word] = shelf.get(word, 0) + 1  #?


def temporary(content: str) -> str:
    with NamedTemporaryFile("w", delete=False) as target:  #~
        target.write(content)  #?
    return target.name

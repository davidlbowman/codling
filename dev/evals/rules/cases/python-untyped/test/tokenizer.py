import re
from collections.abc import Iterator
from contextlib import contextmanager


class Tokenizer:
    pattern = re.compile(r"\d+|\w+|[^\w\s]")

    def __init__(self, text: str) -> None:
        self.text = text
        self.depth = 0

    def tokens(self):  #~
        for match in self.pattern.finditer(self.text):
            yield match.group()

    @contextmanager
    def nested(self) -> Iterator[int]:
        self.depth += 1
        yield self.depth
        self.depth -= 1

    @property  #<
    def length(self):  #~
        return len(self.text)

    @length.setter  #<
    def length(self, value) -> None:  #~
        self.text = self.text[:value]

    def __enter__(self) -> "Tokenizer":
        return self

    def __exit__(self, *_) -> None:  #~
        self.text = ""

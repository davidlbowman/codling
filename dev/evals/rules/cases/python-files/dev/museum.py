"""Opening hours of the museum. Every door has an `open` of its own."""
from dataclasses import dataclass, field
from pathlib import PurePosixPath


@dataclass
class Door:
    name: str
    is_open: bool = False

    def open(self) -> "Door":
        self.is_open = True
        return self


@dataclass
class Museum:
    doors: list[Door] = field(default_factory=list)
    guestbook: list[str] = field(default_factory=list)

    def open(self, hour: int) -> int:
        return sum(door.open().is_open for door in self.doors) if hour >= 9 else 0

    def write(self, text: str) -> None:
        self.guestbook.append(text)

    def read(self) -> str:
        return "\n".join(self.guestbook)


def picture_url(museum: str, picture: str) -> str:
    return str(PurePosixPath("/museums") / museum / picture)

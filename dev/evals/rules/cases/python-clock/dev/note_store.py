import datetime as dt
import time as clock
from dataclasses import dataclass, field


@dataclass
class Note:
    text: str
    created: float = field(default_factory=clock.time)  #~
    edited: list[dt.datetime] = field(default_factory=list)

    def edit(self, text: str) -> None:
        self.text = text
        self.edited.append(dt.datetime.now(tz=dt.UTC))  #~

    def title(self) -> str:
        made = clock.gmtime(self.created)
        return f"{clock.strftime('%d.%m.%Y', made)} {self.text[:20]}"


def newest(notes: list[Note]) -> Note:
    return max(notes, key=lambda note: note.created)


def export_name() -> str:
    return clock.strftime("notes-%Y%m%d.json")  #~

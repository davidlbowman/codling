import os
import uuid as ids
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Event:
    name: str
    id: ids.UUID = field(default_factory=ids.uuid4)  #~
    trace: str = field(default_factory=lambda: os.urandom(8).hex())  #~


@dataclass
class Stream:
    events: list[Event] = field(default_factory=list)

    def emit(self, name: str) -> Event:
        event = Event(name)
        self.events.append(event)
        return event

    def find(self, wanted: str) -> Event | None:
        return next((event for event in self.events if event.id == ids.UUID(wanted)), None)


def child(event: Event, name: str) -> Event:
    return Event(name, id=ids.uuid1(), trace=event.trace)  #?

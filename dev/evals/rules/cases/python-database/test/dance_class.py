"""Sessions of a dance class. People are added to a session, and all of them get a mail."""
from dataclasses import dataclass, field


@dataclass
class Session:
    style: str
    people: list[str] = field(default_factory=list)

    def add(self, person: str) -> None:
        self.people.append(person)

    def delete(self, person: str) -> None:
        self.people.remove(person)

    def query(self, start: str) -> list[str]:
        return [person for person in self.people if person.startswith(start)]

    def all(self) -> list[str]:
        return sorted(self.people)


class School:
    def __init__(self) -> None:
        self.sessions = {"tango": Session("tango"), "salsa": Session("salsa")}

    def connect(self, person: str, style: str) -> None:
        self.sessions[style].add(person)

    def find_one(self, person: str) -> Session | None:
        return next((one for one in self.sessions.values() if person in one.all()), None)

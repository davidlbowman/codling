"""Threads of the forum."""
from dataclasses import dataclass, field
from datetime import datetime


@dataclass
class Thread:
    subject: str
    opened: datetime
    posts: list[str] = field(default_factory=list)
    locked: bool = False

    def start(self, first: str) -> "Thread":
        self.posts.insert(0, first)
        return self


def start_thread(subject: str, body: str, now: datetime) -> Thread:
    return Thread(subject, opened=now).start(body)


def background(theme: str) -> str:
    return {"dark": "#111111", "light": "#fafafa"}.get(theme, "#ffffff")


def summary(threads: list[Thread]) -> str:
    busy = max(threads, key=lambda thread: len(thread.posts))
    return f"{len(threads)} threads, the busiest is {busy.subject!r}"

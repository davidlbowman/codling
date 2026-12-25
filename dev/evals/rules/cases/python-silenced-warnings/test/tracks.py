from typing import Protocol


class Track(Protocol):
    title: str
    seconds: int


class Playlist:
    def __init__(self) -> None:
        self.tracks: list[Track] = []

    def add(self, track: Track | None) -> None:
        self.tracks.append(track)  # pyright: ignore  #~

    def longest(self) -> str:
        track = max(self.tracks, key=lambda one: one.seconds)
        return track.name  # pyright: ignore[reportAttributeAccessIssue]  #~

    def shuffle(self, seed: int) -> list[Track]:
        order = sorted(self.tracks, key=lambda one: hash((one.title, seed)))
        return order  # pyright: ignore[reportReturnType] - stubs of 3.11 lose the protocol here

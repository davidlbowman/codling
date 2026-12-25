import warnings
from warnings import filterwarnings as mute, simplefilter

mute("ignore", module="legacy_calendar")  #~


class Schedule:
    def __init__(self, slots: dict[str, str]) -> None:
        self.slots = slots

    def swap(self, first: str, second: str) -> None:
        self.slots[first], self.slots[second] = self.slots[second], self.slots[first]

    def merge(self, other: "Schedule") -> "Schedule":
        with warnings.catch_warnings(record=True) as caught:
            simplefilter("always")
            merged = Schedule(self.slots | other.slots)
        if caught:
            raise ValueError(str(caught[0].message))
        return merged

    def find(self, person: str) -> str | None:
        for slot, name in self.slots.items():  # noqa: PERF102  # ty: ignore[invalid-return]  #~
            if name == person:
                return slot
        return None

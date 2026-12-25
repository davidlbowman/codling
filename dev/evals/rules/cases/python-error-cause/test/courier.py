from typing import NoReturn


class CourierError(RuntimeError):
    pass


def fail(reason: str) -> NoReturn:
    raise CourierError(reason)


class Courier:
    def __init__(self, zones: dict[str, int]) -> None:
        self.zones = zones

    def price(self, zone: str) -> int:
        try:
            return self.zones[zone]
        except LookupError:
            fail(f"we do not deliver to {zone}")  #?

    def cheapest(self) -> str:
        try:
            return min(self.zones, key=lambda zone: self.zones[zone])
        except ValueError:
            try:
                return next(iter(self.zones))
            except StopIteration:
                raise CourierError("there are no zones")  #~

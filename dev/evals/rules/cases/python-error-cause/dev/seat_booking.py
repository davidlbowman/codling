from dataclasses import dataclass, field


class SeatTaken(Exception):
    def __init__(self, seat: str) -> None:
        super().__init__(f"seat {seat} is taken")


class NoSuchSeat(Exception):
    pass


@dataclass
class Hall:
    seats: dict[str, str | None] = field(default_factory=dict)

    def book(self, seat: str, guest: str) -> None:
        try:
            holder = self.seats[seat]
        except KeyError as missing:
            if seat.lower() in self.seats:
                raise NoSuchSeat(f"did you mean {seat.lower()}?") from missing
            raise NoSuchSeat(seat)  #~
        if holder is not None:
            raise SeatTaken(seat)
        self.seats[seat] = guest

    def free(self, seat: str) -> None:
        if seat not in self.seats:
            raise NoSuchSeat(seat)
        self.seats[seat] = None

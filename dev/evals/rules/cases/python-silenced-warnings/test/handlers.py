import sys
from types import FrameType


class Handler:
    def handle(self, signum, frame: FrameType | None) -> None:  # noqa: ANN001  #~
        sys.exit(signum)

    def __eq__(self, other: "Handler") -> bool:  # type: ignore[override]  #~
        return self.__dict__ == other.__dict__

    def reset(  # noqa: PLR0913  #~
        self,
        first: int,
        second: int,
        third: int,
        fourth: int,
        fifth: int,
    ) -> int:
        return first + second + third + fourth + fifth


# flake8: noqa  #~
TABLE = {1:"one",2:"two"}

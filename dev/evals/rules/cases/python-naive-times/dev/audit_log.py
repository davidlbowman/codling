from datetime import datetime as moment
from datetime import timezone
from typing import NamedTuple


class Record(NamedTuple):
    who: str
    what: str
    at: moment


def from_row(row: tuple[str, str, float]) -> Record:
    who, what, seconds = row
    return Record(who, what, moment.fromtimestamp(seconds))  #~


def to_row(record: Record) -> tuple[str, str, float]:
    return record.who, record.what, record.at.timestamp()


def newest(records: list[Record]) -> Record:
    oldest = moment.min  #~
    empty = Record("", "", oldest.replace(tzinfo=timezone.utc))
    return max(records, key=lambda record: record.at, default=empty)

"""Checks files that were sent. The raise from one level to the next is described in the wiki."""
import binascii
from collections.abc import Iterable


class Corrupt(ExceptionGroup):
    pass


def decode(line: str) -> bytes:
    return binascii.unhexlify(line)


def decode_all(lines: Iterable[str]) -> list[bytes]:
    parts: list[bytes] = []
    problems: list[Exception] = []
    for line in lines:
        try:
            parts.append(decode(line))
        except binascii.Error as error:
            problems.append(error)
    if problems:
        raise Corrupt("some lines are damaged", problems)
    return parts


def first(lines: list[str]) -> bytes:
    try:
        return decode(lines[0])
    except IndexError as error:
        new = EOFError("there is no first line")
        raise new.with_traceback(None) from error

import gzip as gz
import io
from pathlib import Path as P


def rotate(log: P, keep: int) -> list[P]:
    older = [log.with_name(f"{log.name}.{number}.gz") for number in range(1, keep + 1)]
    with gz.open(older[0], "wt") as packed:  #~
        packed.writelines(  #?
            line
            for line in log.open()  #~
            if "DEBUG" not in line
        )
    return older


def tail(log: P, count: int) -> list[str]:
    with io.open(log, encoding="utf-8", errors="replace") as source:  #~
        return source.readlines()[-count:]  #?


def unpack(content: bytes) -> str:
    return gz.decompress(content).decode()

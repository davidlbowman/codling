import argparse
import os
from dataclasses import dataclass, field


@dataclass
class Credentials:
    user: str = field(default_factory=lambda: os.environ["INGEST_USER"])  #~
    token: str = field(default_factory=lambda: os.environ["INGEST_TOKEN"])  #~


def parser() -> argparse.ArgumentParser:
    result = argparse.ArgumentParser(prog="ingest")
    result.add_argument("source")
    result.add_argument(
        "--batch",
        type=int,
        default=os.environ.get("INGEST_BATCH", 500),  #~
        help="rows for each batch, or INGEST_BATCH",
    )
    return result


def batches(total: int, size: int) -> int:
    return -(-total // size)

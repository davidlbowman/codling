from dataclasses import dataclass
from datetime import date
from typing import Any


@dataclass
class Invoice:
    number: int
    issued: date
    lines: list[dict[str, Any]]


def layout(
    invoice: Invoice,
    *,
    logo: bytes | None = None,
    margins: tuple[int, int] = (20, 20),
) -> list[str]:
    width = 100 - sum(margins)
    head = f"Invoice {invoice.number}".ljust(width)
    return [head if logo is None else f"[logo] {head}", invoice.issued.isoformat()]


def footer(  #<
    invoice: Invoice,
    page: int,
    pages,  #~
) -> str:
    return f"{invoice.number}, page {page} of {pages}"


def render(  #~
    invoice: Invoice,
    copies: int = 1,
):
    return [layout(invoice) + [footer(invoice, 1, 1)] for _ in range(copies)]

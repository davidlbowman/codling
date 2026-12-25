# needs: requests
from concurrent.futures import Executor
from decimal import Decimal
from functools import partial

from requests import Session, get as fetch


def current_price(session: Session, sku: str) -> Decimal:
    with session.get(f"https://shop.example.com/p/{sku}.json", timeout=3) as page:  #~
        return Decimal(page.json()["price"])


def alive(url: str) -> bool:
    return fetch(url, timeout=1).ok  #~


def watch(skus: list[str], pool: Executor) -> dict[str, Decimal]:
    session = Session()  #?
    prices = pool.map(partial(current_price, session), skus)
    return dict(zip(skus, prices))


def cheapest(prices: dict[str, Decimal]) -> str:
    return min(prices, key=lambda sku: prices[sku])

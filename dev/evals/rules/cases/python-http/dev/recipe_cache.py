"""Keeps the recipes that people looked at last."""
from collections import OrderedDict


class RecipeCache:
    def __init__(self, size: int = 128) -> None:
        self._items: OrderedDict[str, str] = OrderedDict()
        self._size = size

    def get(self, url: str, default: str | None = None) -> str | None:
        if url in self._items:
            self._items.move_to_end(url)
        return self._items.get(url, default)

    def post(self, url: str, body: str) -> None:
        self._items[url] = body
        while len(self._items) > self._size:
            self._items.popitem(last=False)


requests = RecipeCache()
requests.post("https://example.com/soup", "Boil everything.")


def soup() -> str | None:
    return requests.get("https://example.com/soup")

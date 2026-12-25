from collections.abc import Iterator

MENU = {"soup": 450, "salad": 700, "stew": 1150}


class NotOnMenu(LookupError):
    """Says which dish we do not have. Callers must not ignore this error."""


def price(dish: str) -> int:
    if dish not in MENU:
        raise NotOnMenu(dish)
    return MENU[dish]


def prices(dishes: list[str]) -> Iterator[str]:
    for dish in dishes:
        try:
            yield f"{dish}: {price(dish) / 100:.2f}"
        except NotOnMenu as error:
            yield f"we have no {error}"


def total(dishes: list[str]) -> tuple[int, list[str]]:
    missing = [dish for dish in dishes if dish not in MENU]
    return sum(MENU.get(dish, 0) for dish in dishes), missing

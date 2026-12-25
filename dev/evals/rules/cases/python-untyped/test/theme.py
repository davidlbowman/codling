from collections.abc import Awaitable, Callable
from dataclasses import dataclass, field
from functools import partial, reduce
from typing import Concatenate, ParamSpec

P = ParamSpec("P")

Color = tuple[int, int, int]
mix: Callable[[Color, Color], Color] = lambda one, two: (
    (one[0] + two[0]) // 2,
    (one[1] + two[1]) // 2,
    (one[2] + two[2]) // 2,
)


@dataclass
class Theme:
    colors: dict[str, Color] = field(default_factory=dict)
    fallback: Color = (0, 0, 0)

    def blend(self, *names: str) -> Color:
        return reduce(mix, (self.colors.get(name, self.fallback) for name in names))


def themed(
    work: Callable[Concatenate[Theme, P], Awaitable[str]], theme: Theme
) -> Callable[P, Awaitable[str]]:
    return partial(work, theme)


def css(theme: Theme, **extra: str) -> str:
    values = {name: "#%02x%02x%02x" % color for name, color in theme.colors.items()}
    return "\n".join(f"--{name}: {value};" for name, value in (values | extra).items())

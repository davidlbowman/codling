"""Shows code to students."""
from string import Template

FIRST = """
def add(a, b):
    return a + b
"""

FUNCTION = Template("def $name($arguments):\n    pass\n")

# An earlier version was: def render(name, arguments): ...


def render(name: str, arguments: list[str]) -> str:
    return FUNCTION.substitute(name=name, arguments=", ".join(arguments))


def functions(source: str) -> list[str]:
    names = []
    for line in source.splitlines():
        if line.startswith("def "):
            names.append(line.removeprefix("def ").partition("(")[0])
    return names


by_length = sorted(functions(FIRST), key=lambda name: len(name))

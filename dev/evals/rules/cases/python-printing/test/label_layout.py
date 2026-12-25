from string import Template
from textwrap import dedent, fill
from warnings import warn

LABEL = Template(dedent("""\
    $name
    $street
    print here: ______
"""))


def label(name: str, street: str) -> str:
    if len(name) > 40:
        warn(f"{name!r} may not fit on the label", stacklevel=2)
    return LABEL.substitute(name=fill(name, 40), street=street)


def sheet(labels: list[str], columns: int) -> list[list[str]]:
    return [labels[start : start + columns] for start in range(0, len(labels), columns)]


class Sheet:
    def __init__(self, stdout: list[str]) -> None:
        self.stdout = stdout

    def write(self, text: str) -> None:
        self.stdout.append(text)

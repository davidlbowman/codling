# needs: jinja2
from jinja2 import DictLoader, Environment, select_autoescape

TEMPLATES = {
    "welcome.html": "<h1>Hello {{ name }}</h1>",
    "bye.txt": "Your ENV has been removed, {{ name }}.",
}

env = Environment(loader=DictLoader(TEMPLATES), autoescape=select_autoescape())
env.globals["product"] = "Orchard"


def render(template: str, **values: str) -> str:
    return env.get_template(template).render(values)


def names() -> list[str]:
    return env.list_templates()


def has_filter(name: str) -> bool:
    return name in env.filters

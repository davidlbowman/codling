import os as system
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")

lookup = system.environ.get  #?


def setting(name: str, parse: Callable[[str], T], default: T) -> T:
    raw = lookup(name)  #~
    return default if raw is None else parse(raw)


class Tenancy:
    max_tenants = setting("MAX_TENANTS", int, 50)
    strict = setting("STRICT_TENANTS", lambda text: text == "yes", False)

    def region(self, tenant: str) -> str:
        regions = {
            name.removeprefix("REGION_").lower(): value
            for name, value in system.environ.items()  #~
            if name.startswith("REGION_")
        }
        return regions.get(tenant, "eu-west-1")

import json
from typing import Any


class ConfigError(Exception):
    pass


def read(text: str) -> dict[str, Any]:
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        raise ConfigError("the config is not valid JSON")  #~


def port(config: dict[str, Any]) -> int:
    try:
        value = int(config["port"])
    except (KeyError, ValueError) as error:
        raise ConfigError("the port is missing or no number") from error
    if value > 65535:
        raise ConfigError(f"port {value} is too high")
    return value

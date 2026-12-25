import sys
from collections.abc import Callable
from typing import Any

EXPECTED = (ValueError, KeyError)
ANYTHING = (Exception, KeyboardInterrupt)


class PluginHost:
    def __init__(self) -> None:
        self.plugins: dict[str, Callable[[Any], Any]] = {}

    def call(self, name: str, value: Any) -> Any:
        try:
            return self.plugins[name](value)
        except EXPECTED:
            return value

    def call_all(self, value: Any) -> Any:
        for name in self.plugins:
            try:
                value = self.call(name, value)
            except ANYTHING:  #~
                del self.plugins[name]
                break
        return value

    def close(self) -> None:
        try:
            self.plugins.clear()
        except Exception as error:  #~
            raised = RuntimeError("close failed")
            raised.__cause__ = error
            sys.stderr.write(str(raised))


def main(host: PluginHost) -> None:
    try:
        host.call_all(None)
    except Exception as error:  #?
        sys.exit(f"plugins failed: {error}")

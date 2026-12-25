"""Reads the user from the headers that the proxy sets for each request."""
from collections.abc import Callable, Iterable
from typing import Any

Environ = dict[str, Any]
App = Callable[[Environ, Callable[..., Any]], Iterable[bytes]]


class RequireUser:
    def __init__(self, app: App) -> None:
        self.app = app

    def __call__(self, environ: Environ, start_response: Callable[..., Any]) -> Iterable[bytes]:
        user = environ.get("HTTP_X_USER")
        if user is None and environ["PATH_INFO"] != "/health":
            start_response("401 Unauthorized", [("Content-Type", "text/plain")])
            return [b"who are you?"]
        environ["app.user"] = user
        return self.app(environ, start_response)

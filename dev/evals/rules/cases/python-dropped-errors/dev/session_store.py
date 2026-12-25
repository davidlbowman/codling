import json
import logging
from typing import Any

logger = logging.getLogger(__name__)


class SessionStore:
    def __init__(self) -> None:
        self.raw: dict[str, str] = {}

    def load(self, key: str) -> dict[str, Any]:
        try:
            return json.loads(self.raw[key])
        except KeyError:  #?
            return {}
        except json.JSONDecodeError:
            logger.exception("session %s is broken, starting a new one", key)
            return {}

    def user_id(self, key: str) -> int | None:
        session = self.load(key)
        try:
            user = int(session["user"])
        except (KeyError, ValueError):  #~
            user = None
        return user

    def drop(self, key: str) -> None:
        try:
            del self.raw[key]
        except Exception:  #~
            ...

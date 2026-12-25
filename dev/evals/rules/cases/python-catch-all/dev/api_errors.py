import builtins
import json
import logging
from typing import Any

log = logging.getLogger("api")


def handle(body: str) -> tuple[int, dict[str, Any]]:
    try:
        request = json.loads(body)
        return 200, {"echo": request["text"]}
    except (json.JSONDecodeError, KeyError) as error:
        return 400, {"error": str(error)}
    except builtins.Exception as error:  #~
        log.critical("unexpected", exc_info=error)
        return 500, {"error": "try again later"}


def logged(body: str) -> tuple[int, dict[str, Any]]:
    status = 0
    try:
        status, answer = handle(body)
        return status, answer
    except Exception:
        log.exception("handle itself is broken")
        raise
    finally:
        log.info("answered %d", status)

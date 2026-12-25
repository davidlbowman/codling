import logging
from os import environ as env, cpu_count

log = logging.getLogger(__name__)

QUEUES = {"preview": 2, "final": 8}


class RenderQueue:
    def __init__(self, name: str) -> None:
        self.name = name
        self.slots = QUEUES.get(name, 1)
        if "RENDER_SLOTS" in env:  #~
            self.slots = int(env["RENDER_SLOTS"])  #~

    def workers(self) -> int:
        available = cpu_count() or 1
        return min(self.slots, available)

    def describe(self) -> str:
        log.debug("queue %s has %d slots", self.name, self.slots)
        return f"{self.name}: {self.workers()} workers"

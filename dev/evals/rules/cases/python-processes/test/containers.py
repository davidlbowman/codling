# needs: docker
import docker
from docker.models.containers import Container


class Sandbox:
    """Tries out what users upload."""

    def __init__(self) -> None:
        self.engine = docker.from_env()

    def run(self, image: str, command: list[str]) -> bytes:
        return self.engine.containers.run(image, command, remove=True)  #?

    def running(self) -> list[str]:
        found: list[Container] = self.engine.containers.list()
        return [container.name or "?" for container in found]

    def stop_all(self) -> None:
        for container in self.engine.containers.list():
            container.stop(timeout=3)

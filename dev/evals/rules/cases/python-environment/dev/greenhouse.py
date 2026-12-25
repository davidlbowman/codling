"""Climate model for the greenhouse. An environment here is the air around plants."""
from dataclasses import dataclass, field


@dataclass
class Environment:
    humidity: float
    celsius: float
    readings: dict[str, float] = field(default_factory=dict)

    def get(self, sensor: str, default: float = 0.0) -> float:
        return self.readings.get(sensor, default)


class Greenhouse:
    def __init__(self, environ: Environment) -> None:
        self.environ = environ

    def needs_water(self) -> bool:
        return self.environ.humidity < 0.4 or self.environ.get("soil") < 0.2

    def report(self) -> str:
        env = self.environ
        return f"getenv is not needed: {env.celsius:.1f} C at {env.humidity:.0%}"

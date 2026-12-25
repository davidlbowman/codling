# in home
# needs: environs
from dataclasses import dataclass

from environs import Env

env = Env()
env.read_env()


@dataclass(frozen=True)
class Secrets:
    stripe_key: str
    webhook_secret: str
    allowed_ips: list[str]


def load() -> Secrets:
    with env.prefixed("PAYMENTS_"):
        return Secrets(
            stripe_key=env.str("STRIPE_KEY"),
            webhook_secret=env.str("WEBHOOK_SECRET"),
            allowed_ips=env.list("ALLOWED_IPS", []),
        )

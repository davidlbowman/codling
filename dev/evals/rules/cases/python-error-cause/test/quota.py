from enum import IntEnum


class Plan(IntEnum):
    FREE = 100
    TEAM = 10_000


class QuotaExceeded(Exception):
    """Raise this from anywhere, also in an except block."""


class Meter:
    def __init__(self, plan: Plan) -> None:
        self.plan = plan
        self.used = 0

    def use(self, amount: int) -> int:
        if amount < 0:
            raise ValueError("amounts are positive")
        if self.used + amount > self.plan:
            raise QuotaExceeded(f"{self.used + amount} is more than {self.plan.value}")
        self.used += amount
        return self.plan - self.used

    def try_use(self, amount: int) -> bool:
        try:
            self.use(amount)
        except QuotaExceeded as error:
            self.last = error
            return False
        return True


def plan(name: str) -> Plan:
    if name not in Plan.__members__:
        raise LookupError(name)
    return Plan[name]

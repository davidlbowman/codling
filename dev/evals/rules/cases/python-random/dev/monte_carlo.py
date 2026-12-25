import random as rnd
from collections.abc import Callable
from statistics import fmean

rnd.seed(1234)  #?
Draw = Callable[[], float]


def simulate(draw: Draw, rounds: int) -> float:
    return fmean(draw() for _ in range(rounds))


def option_price(spot: float, strike: float, spread: float) -> float:
    def payoff() -> float:
        return max(spot + rnd.gauss(0, spread) - strike, 0)  #~

    return simulate(payoff, 10_000)


def dart() -> float:
    x, y = rnd.uniform(-1, 1), rnd.uniform(-1, 1)  #~
    return 4.0 if x * x + y * y <= 1 else 0.0


def pi(rounds: int) -> float:
    return simulate(dart, rounds)

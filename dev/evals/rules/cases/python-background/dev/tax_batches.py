from concurrent import futures
from decimal import Decimal


def tax(amount: Decimal) -> Decimal:
    return (amount * Decimal("0.19")).quantize(Decimal("0.01"))


def all_taxes(amounts: list[Decimal]) -> list[Decimal]:
    with futures.ThreadPoolExecutor(max_workers=8) as pool:  #?
        return list(pool.map(tax, amounts))  #~


def first_finished(amounts: list[Decimal], pool: futures.Executor) -> Decimal:
    waiting = [pool.submit(tax, amount) for amount in amounts]  #~
    done, _ = futures.wait(waiting, return_when=futures.FIRST_COMPLETED)
    return done.pop().result()


def total(amounts: list[Decimal]) -> Decimal:
    return sum(all_taxes(amounts), Decimal(0))

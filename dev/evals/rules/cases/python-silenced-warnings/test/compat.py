# mypy: ignore-errors  #~
import sys

if sys.version_info >= (3, 13):
    from warnings import deprecated
else:
    def deprecated(message):
        def mark(work):
            work.__deprecated__ = message
            return work

        return mark


@deprecated("use total() instead")
def sum_all(values: list[int]) -> int:
    return total(values)


def total(values: list[int]) -> int:
    return sum(values)

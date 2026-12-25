import random
from uuid import uuid4


def insertion_sort(values: list[int]) -> list[int]:
    result: list[int] = []
    for value in values:
        index = next((i for i, other in enumerate(result) if other > value), len(result))
        result.insert(index, value)
    return result


def test_like_builtin() -> None:
    for _ in range(50):
        values = [random.randrange(100) for _ in range(random.randint(0, 30))]
        assert insertion_sort(values) == sorted(values)


def test_unique_names() -> None:
    assert len({str(uuid4()) for _ in range(100)}) == 100

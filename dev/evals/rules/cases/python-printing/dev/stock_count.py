from collections import Counter


def count(items: list[str]) -> Counter[str]:
    result = Counter(items)
    print(f"counted {len(items)} items")  #~
    return result


def show(result: Counter[str]) -> None:
    for name, number in result.most_common():
        print(name, number, sep="\t")  #~


def restock(result: Counter[str], minimum: int) -> list[str]:
    missing = [name for name in result if result[name] < minimum]
    if not missing:
        print()  #~
    return missing

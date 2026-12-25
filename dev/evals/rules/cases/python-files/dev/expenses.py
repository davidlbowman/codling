import csv
from collections import defaultdict
from decimal import Decimal


def by_category(path: str) -> dict[str, Decimal]:
    result: dict[str, Decimal] = defaultdict(Decimal)
    with open(path, newline="") as source:  #~
        for row in csv.DictReader(source):  #?
            result[row["category"]] += Decimal(row["amount"])
    return dict(result)


def append(path: str, category: str, amount: Decimal) -> None:
    target = open(path, "a", newline="")  #~
    try:
        csv.writer(target).writerow([category, amount])  #?
    finally:
        target.close()

# needs: python-decouple
from decimal import Decimal

from decouple import Csv, config

FUEL_SURCHARGE = config("FUEL_SURCHARGE", default="0.07", cast=Decimal)  #~
REMOTE_ZONES = config("REMOTE_ZONES", default="", cast=Csv())  #~

BASE = {"small": Decimal("3.90"), "medium": Decimal("5.90"), "large": Decimal("9.90")}


def rate(size: str, zone: str) -> Decimal:
    price = BASE[size]
    if zone in REMOTE_ZONES:
        price += Decimal("4.50")
    return (price * (1 + FUEL_SURCHARGE)).quantize(Decimal("0.01"))

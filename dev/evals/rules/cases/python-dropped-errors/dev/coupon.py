import logging
from decimal import Decimal, InvalidOperation

log = logging.getLogger("shop.coupon")


def parse_amount(text: str) -> Decimal | None:
    try:
        return Decimal(text)
    except InvalidOperation:  #~
        return None


def apply(total: Decimal, coupons: list[dict[str, str]]) -> Decimal:
    for coupon in coupons:
        try:
            total -= Decimal(coupon["amount"])
        except KeyError:  #~
            pass
        except InvalidOperation as error:
            log.warning("coupon %s is broken: %s", coupon, error)
    return max(total, Decimal(0))

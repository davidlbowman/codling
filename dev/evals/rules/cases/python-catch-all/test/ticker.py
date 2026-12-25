# needs: httpx, pydantic
from decimal import Decimal

import httpx
import pydantic


class Quote(pydantic.BaseModel):
    symbol: str
    price: Decimal


def parse(response: httpx.Response) -> Quote | None:
    try:
        response.raise_for_status()
        return Quote.model_validate_json(response.content)
    except httpx.HTTPStatusError as error:
        if error.response.status_code == httpx.codes.NOT_FOUND:
            return None
        raise
    except pydantic.ValidationError as error:
        raise ValueError(f"{error.error_count()} fields are wrong") from error


def price(response: httpx.Response, default: Decimal) -> Decimal:
    try:
        quote = parse(response)
    except (ValueError, httpx.HTTPError):
        return default
    return default if quote is None else quote.price

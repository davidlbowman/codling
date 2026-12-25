"""Settings of the storefront, loaded once by the web process."""
import os
from dataclasses import dataclass


@dataclass(frozen=True)
class Settings:
    database_url: str
    currency: str
    debug: bool
    page_size: int


def load_settings() -> Settings:
    return Settings(
        database_url=os.environ["DATABASE_URL"],  #~
        currency=os.environ.get("SHOP_CURRENCY", "EUR"),  #~
        debug=os.getenv("SHOP_DEBUG") == "1",  #~
        page_size=24,
    )


def is_production(settings: Settings) -> bool:
    return not settings.debug and "localhost" not in settings.database_url

# in home
# needs: requests
from typing import Any

import requests
from requests.adapters import HTTPAdapter
from urllib3.util import Retry


def session() -> requests.Session:
    result = requests.Session()
    result.mount("https://", HTTPAdapter(max_retries=Retry(total=3, backoff_factor=0.5)))
    return result


_shared = session()


def call(method: str, url: str, **options: Any) -> Any:
    response = _shared.request(method, url, timeout=10, **options)
    response.raise_for_status()
    return response.json()

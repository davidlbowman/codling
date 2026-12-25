# in home
import http.client
import json
from typing import Any


class Gateway:
    def __init__(self, host: str) -> None:
        self.host = host

    def fetch(self, path: str) -> Any:
        connection = http.client.HTTPSConnection(self.host, timeout=8)
        try:
            connection.request("GET", path, headers={"Accept": "application/json"})
            response = connection.getresponse()
            if response.status != http.client.OK:
                raise OSError(f"{path} answered {response.status}")
            return json.load(response)
        finally:
            connection.close()

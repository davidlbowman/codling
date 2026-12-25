import json
from urllib import request as web
from urllib.error import HTTPError
from urllib.parse import quote


class Geocoder:
    endpoint = "https://geo.example.com/search/"

    def __init__(self, key: str) -> None:
        self.key = key

    def locate(self, address: str) -> tuple[float, float] | None:
        query = web.Request(self.endpoint + quote(address), headers={"X-Key": self.key})  #?
        try:
            with web.urlopen(query, timeout=4) as reply:  #~
                found = json.load(reply)
        except HTTPError as error:
            if error.code == 404:
                return None
            raise
        return found["lat"], found["lon"]

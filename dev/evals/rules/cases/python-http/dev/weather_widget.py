# needs: requests
from dataclasses import dataclass

import requests

API = "https://weather.example.com/v2"


@dataclass
class Forecast:
    city: str
    high: float
    low: float


def forecast(city: str) -> Forecast:
    response = requests.get(f"{API}/forecast", params={"q": city}, timeout=5)  #~
    response.raise_for_status()
    body = response.json()
    return Forecast(city=city, high=body["high"], low=body["low"])


def report_outage(city: str, reason: str) -> bool:
    answer = requests.post(  #~
        f"{API}/outages",
        json={"city": city, "reason": reason},
        timeout=5,
    )
    return answer.status_code == requests.codes.accepted

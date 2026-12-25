"""Turns answers of the carrier into labels."""
from dataclasses import dataclass
from http import HTTPStatus
from ipaddress import ip_address
from typing import Protocol


class Response(Protocol):
    status_code: int

    def json(self) -> dict[str, str]: ...


@dataclass
class Label:
    tracking: str
    url: str


def to_label(response: Response) -> Label:
    if response.status_code != HTTPStatus.CREATED:
        raise ValueError(f"no label, the carrier said {response.status_code}")
    body = response.json()
    return Label(body["tracking"], f"https://carrier.example.com/t/{body['tracking']}")


def from_office(address: str) -> bool:
    return ip_address(address).is_private


def retry(status: int) -> bool:
    return status in {HTTPStatus.BAD_GATEWAY, HTTPStatus.SERVICE_UNAVAILABLE}

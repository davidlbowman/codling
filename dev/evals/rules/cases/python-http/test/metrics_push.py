import socket
from collections.abc import Mapping
from xmlrpc.client import ServerProxy


def encode(name: str, value: float, tags: Mapping[str, str]) -> bytes:
    suffix = ",".join(f"{key}:{tags[key]}" for key in sorted(tags))
    return f"{name}:{value}|g|#{suffix}".encode()


class Statsd:
    def __init__(self, host: str, port: int = 8125) -> None:
        self.address = (host, port)
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)  #?

    def gauge(self, name: str, value: float, **tags: str) -> None:
        self.sock.sendto(encode(name, value, tags), self.address)  #~


def rack_temperature(url: str, rack: int) -> float:
    monitor = ServerProxy(url)  #?
    return float(str(monitor.rack.temperature(rack)))  #~


def reachable(host: str) -> bool:
    try:
        socket.create_connection((host, 443), timeout=1).close()  #~
    except OSError:
        return False
    return True

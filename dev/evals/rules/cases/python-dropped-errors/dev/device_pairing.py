from contextlib import suppress


class PairingError(Exception):
    pass


class Device:
    def __init__(self, address: str) -> None:
        self.address = address
        self.paired = False

    def pair(self, code: str) -> None:
        if len(code) != 6:
            raise PairingError(f"{code!r} is not a code")
        self.paired = True


def pair_any(devices: list[Device], code: str) -> Device | None:
    for device in devices:
        with suppress(PairingError):  #~
            device.pair(code)
            return device
    return None


def forget(registry: dict[str, Device], address: str) -> None:
    # Forgetting twice is fine, because the user only wants it gone.
    with suppress(KeyError):
        del registry[address]

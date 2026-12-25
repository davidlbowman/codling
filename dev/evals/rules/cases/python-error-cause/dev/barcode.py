class BarcodeError(Exception):
    @classmethod
    def at(cls, position: int) -> "BarcodeError":
        return cls(f"bad character at {position}")


def digits(code: str) -> list[int]:
    result: list[int] = []
    for position, character in enumerate(code):
        try:
            result.append(int(character))
        except ValueError:
            if character in " -":
                continue
            elif character == "O":
                result.append(0)
            else:
                raise BarcodeError.at(position)  #~
    return result


def check(code: str) -> None:
    try:
        numbers = digits(code)
    except BarcodeError as error:
        failure = ValueError(f"{code} is unreadable")
        failure.__cause__ = error
        raise failure
    odd, even = sum(numbers[::2]), sum(numbers[1::2])
    if (odd + 3 * even) % 10:
        raise BarcodeError("the check digit is wrong")

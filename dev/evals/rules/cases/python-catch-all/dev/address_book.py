from email.utils import parseaddr


class AddressError(Exception):
    """A line is not an address."""


class ExceptionList:
    def __init__(self) -> None:
        self.names: set[str] = set()


def parse(line: str) -> tuple[str, str]:
    name, address = parseaddr(line)
    if "@" not in address:
        raise AddressError(line)
    return name, address


def parse_all(lines: list[str], exceptions: ExceptionList) -> dict[str, str]:
    book = {}
    for line in lines:
        try:
            name, address = parse(line)
        except (AddressError, UnicodeError) as error:
            exceptions.names.add(str(error))
        else:
            if name not in exceptions.names:
                book[name] = address
    return book

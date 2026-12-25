"""The errors of our library, and what callers should do about each."""
import errno


class Exceptional(Exception):
    code = 1


class NotFound(Exceptional):
    code = errno.ENOENT


class Denied(Exceptional):
    code = errno.EACCES


BY_CODE: dict[int, type[Exceptional]] = {kind.code: kind for kind in (NotFound, Denied)}


def from_os(error: OSError) -> Exception:
    return BY_CODE.get(error.errno or 0, Exceptional)(error.strerror)


def exit_code(error: BaseException) -> int:
    match error:
        case Exceptional():
            return error.code
        case Exception():
            return 1
        case _:
            return 130


def is_final(error: Exception) -> bool:
    return isinstance(error, (NotFound, Denied))

import logging
from collections.abc import Callable

log = logging.getLogger(__name__)


class ImageImport:
    def __init__(self, decode: Callable[[bytes], object]) -> None:
        self.decode = decode
        self.images: list[object] = []

    def add(self, content: bytes) -> bool:
        try:
            self.images.append(self.decode(content))
        except Exception:  #~
            log.exception("could not import an image")
            return False
        return True

    def add_all(self, contents: list[bytes]) -> int:
        try:
            return sum(self.add(content) for content in contents)
        except:  #~
            return 0

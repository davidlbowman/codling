from collections.abc import Callable


class UpdateFailed(Exception):
    pass


class Updater:
    def __init__(self, write: Callable[[bytes], None]) -> None:
        self.write = write
        self.failure: Exception | None = None

    def update(self, image: bytes) -> None:
        if not image.startswith(b"FW"):
            raise UpdateFailed("this is not a firmware image")
        try:
            self.write(image)
        except TimeoutError as error:
            self.failure = error
        else:
            if len(image) % 2:
                raise UpdateFailed("the image has an odd size")

        if self.failure is not None:
            raise UpdateFailed("the device did not answer") from self.failure

    def ensure(self) -> None:
        try:
            self.update(b"FW00")
        finally:
            self.failure = None

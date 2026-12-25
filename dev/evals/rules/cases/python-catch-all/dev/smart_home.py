from collections.abc import Callable


class Lamp:
    def __init__(self, switch: Callable[[bool], None]) -> None:
        self.switch = switch
        self.broken = False

    def on(self) -> None:
        try:
            self.switch(True)
        except (OSError, Exception):  #~
            self.broken = True

    def off(self) -> None:
        try:
            self.switch(False)
        except ConnectionError:
            self.broken = True
        except Exception as error:  #~
            print(error)

    def toggle(self, tries: int) -> None:
        try:
            self.on()
        except Exception:  #?
            if tries == 0:
                raise
            self.toggle(tries - 1)

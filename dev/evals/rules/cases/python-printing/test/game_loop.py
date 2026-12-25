import os
import sys as system
from functools import partial

shout = partial(print, end="!\n", flush=True)  #?


class Game:
    def __init__(self, secret: int) -> None:
        self.secret = secret
        self.tries = 0

    def guess(self, number: int) -> bool:
        self.tries += 1
        match number:
            case self.secret:
                shout("correct")  #~
            case _:
                system.stdout.buffer.write(b"wrong\n")  #~
        return number == self.secret

    def play(self) -> int:
        while not self.guess(int(input("your guess: "))):  #?
            os.write(1, b"try again\n")  #~
        return self.tries

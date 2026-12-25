import unittest


class Translated(Exception):
    pass


def translate(work):
    try:
        work()
    except ZeroDivisionError as error:
        raise Translated from error


class TranslationTest(unittest.TestCase):
    def test_cause(self) -> None:
        try:
            translate(lambda: 1 / 0)
        except Translated as error:
            if not isinstance(error.__cause__, ZeroDivisionError):
                raise RuntimeError("lost the cause")

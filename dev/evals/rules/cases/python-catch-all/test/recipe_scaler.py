from fractions import Fraction


def amount(text: str) -> Fraction | None:
    try:
        return Fraction(text)
    except (ValueError, ZeroDivisionError):
        return None


def scale(lines: dict[str, str], factor: Fraction) -> dict[str, str]:
    result = {}
    for name, text in lines.items():
        value = amount(text)
        try:
            result[name] = str(value * factor)
        except BaseException:  #~
            result[name] = text
    return result


def parse_factor(text: str) -> Fraction:
    try:
        return Fraction(text)
    except (  #~
        TypeError,
        Exception,
    ):  # one portion, so that people can still cook
        return Fraction(1)

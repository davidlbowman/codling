import sys


class Scoreboard:
    def __init__(self) -> None:
        self.scores: dict[str, int] = {}
        self.problems: list[str] = []

    def record(self, player: str, answer: str, right: int) -> None:
        try:
            points = 10 if int(answer) == right else 0
        except ValueError:
            self.problems.append(f"{player} answered {answer!r}, which is no number")
            points = 0
        self.scores[player] = self.scores.get(player, 0) + points

    def winner(self) -> str:
        try:
            return max(self.scores, key=lambda name: self.scores[name])
        except ValueError as error:
            error.add_note("nobody has played yet")
            raise


def main(answers: list[str]) -> None:
    board = Scoreboard()
    for answer in answers:
        board.record("you", answer, 42)
    if board.problems:
        sys.exit("\n".join(board.problems))

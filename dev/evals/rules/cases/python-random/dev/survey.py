"""Random people answer our questions."""
from collections.abc import Sequence
from dataclasses import dataclass


@dataclass
class Choice:
    text: str
    votes: int = 0


class Question:
    def __init__(self, text: str, choices: Sequence[Choice]) -> None:
        self.text = text
        self.choices = choices

    def choice(self, number: int) -> Choice:
        return self.choices[number]

    def sample(self) -> str:
        return " / ".join(choice.text for choice in self.choices)

    def shuffle(self, order: Sequence[int]) -> "Question":
        return Question(self.text, [self.choices[index] for index in order])


RANDOM_SEED_HELP = "call random.seed(1) to get the same people again"


def leading(question: Question) -> Choice:
    return max(question.choices, key=lambda one: one.votes)

# needs: pandas, pyarrow
import pandas as pd


def load(path: str) -> pd.DataFrame:
    answers = pd.read_csv(path, sep=";")  #~
    return answers.dropna(subset=["question", "score"])


def average(answers: pd.DataFrame) -> pd.Series:
    return answers.groupby("question")["score"].mean().sort_values()


def export(answers: pd.DataFrame, path: str) -> None:
    average(answers).to_frame("average").to_parquet(path)  #~


def as_html(answers: pd.DataFrame) -> str:
    return average(answers).to_frame("average").to_html()


def as_text(answers: pd.DataFrame) -> str:
    return answers.to_csv(index=False)

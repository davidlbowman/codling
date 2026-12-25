# needs: numpy, pyyaml, joblib
import fileinput
import logging
from logging.handlers import RotatingFileHandler

import joblib
import numpy as np
import yaml


def store(name: str, scores: np.ndarray) -> None:
    np.save(f"{name}.npy", scores)  #~


def best(name: str) -> float:
    return float(np.loadtxt(name, delimiter=",").max())  #~


def players(names: list[str]) -> list[str]:
    return [line.strip() for line in fileinput.input(names)]  #~


def rules(text: str) -> dict[str, int]:
    return yaml.safe_load(text)


def model(name: str) -> object:
    return joblib.load(name)  #~


def logger() -> logging.Logger:
    result = logging.getLogger("scores")
    result.addHandler(RotatingFileHandler("scores.log", maxBytes=100_000))  #?
    return result

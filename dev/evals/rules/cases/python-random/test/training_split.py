# needs: numpy, scikit-learn
import numpy as np
from sklearn.model_selection import train_test_split


def split(rows: np.ndarray, share: float) -> tuple[np.ndarray, np.ndarray]:
    train, test = train_test_split(rows, test_size=share)  #~
    return train, test


def repeatable(rows: np.ndarray, share: float) -> tuple[np.ndarray, np.ndarray]:
    train, test = train_test_split(rows, test_size=share, random_state=42)  #?
    return train, test


def noisy(rows: np.ndarray, strength: float) -> np.ndarray:
    return rows + np.random.normal(0, strength, rows.shape)  #~


def bootstrap(rows: np.ndarray) -> np.ndarray:
    generator = np.random.default_rng()  #?
    return rows[generator.integers(0, len(rows), len(rows))]  #~

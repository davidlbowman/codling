# needs: numpy
import warnings

import numpy as np


def brightness(counts: np.ndarray, seconds: np.ndarray) -> np.ndarray:
    with np.errstate(divide="ignore"):  #?
        return -2.5 * np.log10(counts / seconds)


def ratio(red: np.ndarray, blue: np.ndarray) -> np.ndarray:
    # Dark pixels are zero in both filters. They become NaN, which the plot leaves out.
    with np.errstate(invalid="ignore"):
        return red / blue


def load(path: str) -> np.ndarray:
    with warnings.catch_warnings(action="ignore"):  #~
        return np.genfromtxt(path, delimiter=",")


def old_flat(image: np.ndarray) -> np.ndarray:
    warnings.simplefilter("ignore", DeprecationWarning)  #~
    return image / np.median(image)

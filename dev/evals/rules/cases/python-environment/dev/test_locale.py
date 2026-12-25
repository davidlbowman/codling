import os

import pytest


def pick_locale(requested: str | None, fallback: str) -> str:
    return (requested or fallback).split(".")[0]


@pytest.fixture
def german(monkeypatch: pytest.MonkeyPatch) -> str:
    monkeypatch.setenv("LANG", "de_DE.UTF-8")
    return os.environ["LANG"]


def test_requested_wins(german: str) -> None:
    assert pick_locale("fr_FR", german) == "fr_FR"


def test_fallback(german: str) -> None:
    assert os.getenv("LANG") == german
    assert pick_locale(None, german) == "de_DE"

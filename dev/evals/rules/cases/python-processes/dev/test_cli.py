import subprocess
import sys

import pytest


@pytest.mark.parametrize("flag", ["-V", "--version"])
def test_version(flag: str) -> None:
    result = subprocess.run([sys.executable, flag], capture_output=True, text=True)
    assert result.stdout.startswith("Python 3")


def test_unknown_flag() -> None:
    with pytest.raises(subprocess.CalledProcessError):
        subprocess.check_call([sys.executable, "--nope"])

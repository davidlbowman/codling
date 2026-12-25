import shlex
from subprocess import DEVNULL, PIPE, CalledProcessError, Popen, run as execute


def command(source: str, target: str, height: int) -> list[str]:
    return ["ffmpeg", "-i", source, "-vf", f"scale=-2:{height}", target]


def convert(source: str, target: str) -> None:
    try:
        execute(command(source, target, 720), check=True, stdout=DEVNULL)  #~
    except CalledProcessError as error:
        raise ValueError(f"{shlex.join(error.cmd)} failed") from error


def duration(source: str) -> float:
    with Popen(["ffprobe", "-show_format", source], stdout=PIPE, text=True) as probe:  #~
        output, _ = probe.communicate()  #?
    for line in output.splitlines():
        if line.startswith("duration="):
            return float(line.partition("=")[2])
    return 0.0

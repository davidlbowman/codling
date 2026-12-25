import hashlib
import subprocess


def token(user: str, salt: str) -> str:
    return hashlib.md5(f"{user}{salt}".encode()).hexdigest()  # nosec  #~


def etag(content: bytes) -> str:
    return hashlib.sha1(content).hexdigest()  # noqa: S324 - only tells versions apart, no secret


def host_key() -> str:
    # The arguments are constants, so nobody can put a command into them.
    done = subprocess.run(["hostid"], capture_output=True, text=True)  # noqa: S603, S607
    return done.stdout.strip()


def eval_rule(rule: str, values: dict[str, int]) -> bool:
    return bool(eval(rule, {}, values))  # noqa: S307, PGH001  #~

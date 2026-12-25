import secrets
import string
import uuid
from datetime import datetime, timedelta


class Invitation:
    def __init__(self, email: str, now: datetime) -> None:
        self.id = uuid.uuid4()  #~
        self.email = email
        self.token = secrets.token_urlsafe(32)  #~
        self.expires = now + timedelta(days=7)

    def accepts(self, token: str) -> bool:
        return secrets.compare_digest(self.token, token)


def pin(length: int = 6) -> str:
    return "".join(secrets.choice(string.digits) for _ in range(length))  #~

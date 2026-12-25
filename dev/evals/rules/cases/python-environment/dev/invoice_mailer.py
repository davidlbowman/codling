from collections.abc import Mapping
from dataclasses import dataclass

HELP = """
Set MAIL_FROM and MAIL_REPLY_TO before starting, for example with
    os.environ["MAIL_FROM"] = "billing@example.com"
"""


@dataclass
class MailSettings:
    sender: str
    reply_to: str | None

    @classmethod
    def from_mapping(cls, environ: Mapping[str, str]) -> "MailSettings":
        sender = environ.get("MAIL_FROM")
        if sender is None:
            raise ValueError("MAIL_FROM is missing" + HELP)
        return cls(sender=sender, reply_to=environ.get("MAIL_REPLY_TO"))


def subject(number: int, settings: MailSettings) -> str:
    return f"Invoice {number} from {settings.sender}"

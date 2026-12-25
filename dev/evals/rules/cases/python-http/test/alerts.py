import smtplib
import ssl
from email.message import EmailMessage


def compose(to: str, text: str) -> EmailMessage:
    message = EmailMessage()
    message["From"] = "alerts@example.com"
    message["To"] = to
    message["Subject"] = text.splitlines()[0]
    message.set_content(text)
    return message


def send_all(host: str, messages: list[EmailMessage]) -> None:
    with smtplib.SMTP_SSL(host, context=ssl.create_default_context()) as server:  #~
        for message in messages:
            server.send_message(message)  #?


def send_plain(host: str, message: EmailMessage) -> None:
    with smtplib.SMTP(host, 587, timeout=10) as server:  #~
        server.starttls()  #?
        server.send_message(message)  #?

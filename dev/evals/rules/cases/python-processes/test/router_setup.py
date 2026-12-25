# needs: pexpect
import re

import pexpect

PROMPT = r"[\w-]+[>#]"


class Router:
    def __init__(self, host: str) -> None:
        self.shell = pexpect.spawn(f"ssh admin@{host}", timeout=15, encoding="utf-8")  #~
        self.shell.expect(PROMPT)

    def send(self, line: str) -> str:
        self.shell.sendline(line)
        self.shell.expect(PROMPT)
        return self.shell.before or ""

    def interfaces(self) -> list[str]:
        return re.findall(r"^(\w+\d/\d)", self.send("show interfaces"), re.M)


def uptime(host: str) -> str:
    return str(pexpect.run(f"ssh {host} uptime", encoding="utf-8")).strip()  #~

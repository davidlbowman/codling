# needs: rich
from dataclasses import dataclass

from rich.console import Console
from rich.table import Table

console = Console()  #?


@dataclass
class Host:
    name: str
    version: str
    healthy: bool


def table(hosts: list[Host]) -> Table:
    result = Table("host", "version", "healthy")
    for host in hosts:
        result.add_row(host.name, host.version, "yes" if host.healthy else "no")
    return result


def show(hosts: list[Host]) -> None:
    console.print(table(hosts))  #~
    if not all(host.healthy for host in hosts):
        console.log("[red]some hosts are down")  #~

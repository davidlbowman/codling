# in home
# needs: rich, typer
import typer
from rich import print as rich_print
from rich.progress import track


def message(text: str) -> None:
    typer.echo(text)


def fancy(text: str) -> None:
    rich_print(f"[bold]{text}[/bold]")


def each(names: list[str]) -> list[str]:
    return [name.strip() for name in track(names)]


def failure(text: str) -> None:
    typer.secho(text, err=True, fg=typer.colors.RED)

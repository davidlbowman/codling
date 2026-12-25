# needs: click
import click

TODOS: list[str] = []


@click.group()
def todo() -> None:
    """Keeps a list of what is left to do."""


@todo.command()
@click.argument("text")
def add(text: str) -> None:
    TODOS.append(text)
    click.echo(f"{len(TODOS)}. {text}")  #~


@todo.command()
def clear() -> None:
    if click.confirm("Remove all?"):  #?
        TODOS.clear()
        click.secho("done", fg="green")  #~


@todo.command()
def count() -> None:
    raise click.ClickException(f"{len(TODOS)} left")

# needs: faker, nanoid
from dataclasses import dataclass

from faker import Faker
from nanoid import generate

people = Faker("de_DE")  #?


@dataclass
class Customer:
    key: str
    name: str
    vip: bool


def customer() -> Customer:
    return Customer(
        key=generate(size=10),  #~
        name=people.name(),  #~
        vip=False,
    )


def customers(count: int) -> list[Customer]:
    return sorted((customer() for _ in range(count)), key=lambda one: one.name)


def initials(one: Customer) -> str:
    return "".join(part[0] for part in one.name.split())

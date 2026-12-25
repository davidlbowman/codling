# needs: faker
import random
import secrets

import pytest
from faker import Faker

fake = Faker()


@pytest.fixture
def customer() -> dict[str, str]:
    return {"name": fake.name(), "city": fake.city(), "id": secrets.token_hex(4)}


@pytest.fixture(autouse=True)
def seed() -> int:
    value = random.randrange(2**32)
    random.seed(value)
    return value

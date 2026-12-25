# needs: requests, pytest
import pytest
import requests


@pytest.fixture
def base_url() -> str:
    return "http://localhost:8080"


@pytest.mark.integration
def test_cart_is_empty(base_url: str) -> None:
    response = requests.get(f"{base_url}/cart", timeout=2)
    assert response.json() == {"items": []}


@pytest.mark.integration
def test_unknown_product(base_url: str) -> None:
    with requests.Session() as session:
        response = session.post(f"{base_url}/cart", json={"sku": "nope"}, timeout=2)
    assert response.status_code == 404

# needs: httpx
from collections.abc import AsyncIterator
from typing import Any

import httpx as http


class CrmSync:
    def __init__(self, client: http.AsyncClient) -> None:
        self._client = client

    async def contacts(self) -> AsyncIterator[dict[str, Any]]:
        url: str | None = "/contacts"
        while url:
            page = (  #<
                (await self._client.get(url))  #~
                .raise_for_status()
                .json()
            )
            for contact in page["items"]:
                yield contact
            url = page.get("next")

    async def push(self, contact: dict[str, Any]) -> None:
        request = self._client.build_request("PUT", f"/contacts/{contact['id']}", json=contact)  #?
        response = await self._client.send(request)  #~
        if response.status_code == http.codes.CONFLICT:
            raise ValueError("somebody else changed this contact")

# pylint: disable=too-many-arguments  #~
from typing import Any


class View:
    # pylint: disable-next=unused-argument  -- the framework always passes the request
    def get(self, request: object, page: int = 1) -> dict[str, int]:
        return {"page": page}

    def post(self, request: Any, **values: Any) -> dict[str, Any]:  # pylint: disable=W0613  #~
        try:
            return self.save(values)
        except Exception as error:  # pylint: disable=broad-except  #~
            return {"error": str(error)}

    def save(self, values: dict[str, Any]) -> dict[str, Any]:
        if not values:
            raise ValueError("nothing to save")
        return values

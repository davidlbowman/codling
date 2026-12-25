# needs: fastapi
from fastapi import APIRouter, HTTPException, status

router = APIRouter()
USERS: dict[int, dict[str, str]] = {}


@router.get("/users/{number}")
def show(number: int) -> dict[str, str]:
    try:
        return USERS[number]
    except KeyError:
        raise HTTPException(status_code=404, detail="no such user")  #~


@router.post("/users/{number}")
def rename(number: int, name: str) -> dict[str, str]:
    try:
        USERS[number]["name"] = name
    except KeyError as error:
        raise HTTPException(  #~
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"no user with {error.args[0]}",
        )
    return USERS[number]

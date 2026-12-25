# needs: fastapi
from fastapi import APIRouter, HTTPException, Request
from fastapi.responses import RedirectResponse

router = APIRouter(prefix="/books")
BOOKS: dict[int, str] = {1: "Middlemarch", 2: "Emma"}


@router.get("/{number}")
async def show(number: int) -> dict[str, str]:
    title = BOOKS.get(number)
    if title is None:
        raise HTTPException(status_code=404)
    return {"title": title}


@router.post("/")
async def add(request: Request) -> dict[str, int]:
    body = await request.json()
    number = max(BOOKS) + 1
    BOOKS[number] = body["title"]
    return {"number": number}


@router.get("/{number}/cover")
async def cover(number: int) -> RedirectResponse:
    return RedirectResponse(f"https://covers.example.com/{number}.jpg")

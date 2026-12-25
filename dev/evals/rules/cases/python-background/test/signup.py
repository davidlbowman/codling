# needs: fastapi
from fastapi import BackgroundTasks, FastAPI
from pydantic import BaseModel

app = FastAPI()
WELCOMED: set[str] = set()


class Signup(BaseModel):
    email: str
    newsletter: bool = False


def welcome(email: str) -> None:
    WELCOMED.add(email)


@app.post("/signup")
async def signup(form: Signup, tasks: BackgroundTasks) -> dict[str, str]:
    tasks.add_task(welcome, form.email)  #~
    if form.newsletter:
        tasks.add_task(welcome, email=f"news+{form.email}")  #~
    return {"status": "ok"}

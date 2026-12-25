# needs: celery
import traceback

from celery import Task, shared_task
from celery.exceptions import MaxRetriesExceededError, Retry


@shared_task(bind=True, max_retries=3)
def resize(self: Task, name: str) -> str:
    try:
        return name.replace(".png", "@2x.png")
    except OSError as error:
        raise self.retry(exc=error)


@shared_task(bind=True)
def clean(self: Task, names: list[str]) -> list[str]:
    left = []
    for name in names:
        try:
            resize.delay(name)
        except (Retry, MaxRetriesExceededError):
            left.append(name)
        except Exception as error:  #~
            traceback.print_exception(error)
            left.append(name)
    return left

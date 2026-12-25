from collections.abc import Callable
from typing import Any


class JobError(Exception):
    pass


ERRORS: dict[type[Exception], type[JobError]] = {OSError: JobError}


class Runner:
    def __enter__(self) -> "Runner":
        return self

    def __exit__(self, kind: Any, error: BaseException | None, trace: Any) -> None:
        if isinstance(error, OSError):
            raise JobError("the job could not use the disk")  #~

    def run(self, job: Callable[[], None]) -> None:
        try:
            job()
        except tuple(ERRORS) as error:
            replacement = ERRORS.get(type(error), JobError)
            raise replacement("the job failed")  #~
        except ExceptionGroup as group:
            first = group.exceptions[0]
            raise first  #?

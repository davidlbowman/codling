"""Files at a court. A file is opened when a case begins and closed when it ends."""
from dataclasses import dataclass, field


class FileClosed(Exception):
    pass


@dataclass
class CaseFile:
    number: str
    documents: list[str] = field(default_factory=list)
    closed: bool = False

    def write(self, document: str) -> None:
        if self.closed:
            raise FileClosed(self.number)
        self.documents.append(document)

    def close(self) -> None:
        self.closed = True


def open_file(number: str) -> CaseFile:
    return CaseFile(number)


def copy(file: CaseFile, number: str) -> CaseFile:
    return CaseFile(number, documents=file.documents.copy())


def read_all(files: list[CaseFile]) -> list[str]:
    return [document for file in files for document in file.documents]

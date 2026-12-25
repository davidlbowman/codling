# needs: sqlalchemy
from sqlalchemy.exc import IntegrityError, NoResultFound
from sqlalchemy.orm import Session


class Conflict(Exception):
    pass


class Missing(Exception):
    pass


class Repository:
    def __init__(self, session: Session) -> None:
        self.session = session

    def add(self, row: object) -> None:
        self.session.add(row)
        try:
            self.session.commit()
        except IntegrityError as error:
            self.session.rollback()
            raise Conflict(str(error.orig))  #?

    def one(self, kind: type[object], key: int) -> object:
        try:
            return self.session.get_one(kind, key)
        except NoResultFound as error:
            raise Missing(key)  #~

# needs: sqlalchemy
from sqlalchemy import ForeignKey, func, select
from sqlalchemy.orm import DeclarativeBase, Mapped, Session, mapped_column


class Base(DeclarativeBase):
    pass


class Reservation(Base):
    __tablename__ = "reservations"

    id: Mapped[int] = mapped_column(primary_key=True)
    table_id: Mapped[int] = mapped_column(ForeignKey("tables.id"))
    guests: Mapped[int]


def reserve(session: Session, table: int, guests: int) -> Reservation:
    reservation = Reservation(table_id=table, guests=guests)
    session.add(reservation)  #?
    session.commit()  #~
    return reservation


def guests(session: Session) -> int:
    wanted = select(func.sum(Reservation.guests))
    return session.scalar(wanted) or 0  #~


def find(session: Session, number: int) -> Reservation | None:
    return session.get(Reservation, number)  #~

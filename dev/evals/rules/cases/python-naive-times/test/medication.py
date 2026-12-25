"""When to take which medicine. Hours of a day belong to the place where the patient is."""
from dataclasses import dataclass
from datetime import date, datetime, time, timedelta
from zoneinfo import ZoneInfo


@dataclass(frozen=True)
class Patient:
    name: str
    zone: str


@dataclass(frozen=True)
class Dose:
    drug: str
    hour: int


def due(patient: Patient, dose: Dose, day: date) -> datetime:
    zone = ZoneInfo(patient.zone)
    return datetime(day.year, day.month, day.day, dose.hour, 0, 0, 0, zone)


def plan(patient: Patient, dose: Dose, start: date, days: int) -> list[datetime]:
    return [due(patient, dose, start + timedelta(days=number)) for number in range(days)]


def is_night(moment: datetime) -> bool:
    return moment.timetz().hour < 6 or moment.date() == date.max


def interval() -> timedelta:
    return timedelta(hours=8)

from datetime import date, datetime, timezone

from clinic_lite import appointments, billing, scheduling
from conftest import NOW, weekday_hours


def utc(*parts):
    return datetime(*parts, tzinfo=timezone.utc)


def twenty_minute_doctor(conn):
    row = scheduling.create_doctor(conn, "Dr Hina Baig", tz="Asia/Karachi", fee_paise=250_000, slot_minutes=20)
    weekday_hours(conn, row["id"])
    return row

def test_a_twenty_minute_doctors_visit_ends_twenty_minutes_later(conn, patient):
    doctor = twenty_minute_doctor(conn)
    visit = appointments.book(conn, patient["id"], doctor["id"], utc(2026, 3, 3, 4, 20), now=NOW)
    assert (visit["starts_at"], visit["ends_at"]) == (utc(2026, 3, 3, 4, 20), utc(2026, 3, 3, 4, 40))


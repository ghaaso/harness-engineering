from datetime import date, datetime, timezone

from clinic_lite import appointments, billing, scheduling
from conftest import NOW, weekday_hours


def utc(*parts):
    return datetime(*parts, tzinfo=timezone.utc)


def twenty_minute_doctor(conn):
    row = scheduling.create_doctor(conn, "Dr Hina Baig", tz="Asia/Karachi", fee_paise=250_000, slot_minutes=20)
    weekday_hours(conn, row["id"])
    return row

def test_a_twenty_minute_doctors_tuesday_has_twelve_slots(conn):
    doctor = twenty_minute_doctor(conn)
    slots = scheduling.slot_starts(conn, doctor, date(2026, 3, 3))
    assert (len(slots), len(set(slots)), slots[-1]) == (12, 12, utc(2026, 3, 3, 7, 40))


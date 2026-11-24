from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_twenty_minute_doctor_offers_twelve_slots_on_a_tuesday(conn):
    doctor = scheduling.create_doctor(conn, "Dr Hina Baig", tz="Asia/Karachi", fee_paise=250_000, slot_minutes=20)
    weekday_hours(conn, doctor["id"])
    assert (doctor["slot_minutes"], len(scheduling.slot_starts(conn, doctor, date(2026, 3, 3)))) == (20, 12)


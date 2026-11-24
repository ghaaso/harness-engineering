from datetime import date, datetime, timezone

from clinic_lite import appointments, scheduling
from conftest import NOW, weekday_hours

UTC = timezone.utc


def doctor_in(conn, name, tz):
    row = scheduling.create_doctor(conn, name, tz=tz, fee_paise=300_000)
    weekday_hours(conn, row["id"])
    return row

def test_a_new_york_doctors_first_slot_of_the_day_can_be_booked(conn, patient):
    doctor = doctor_in(conn, "Dr James Carter", "America/New_York")
    first = datetime(2026, 3, 3, 14, 0, tzinfo=UTC)  # Tuesday 09:00 in New York
    visit = appointments.book(conn, patient["id"], doctor["id"], first, now=NOW)
    assert visit["starts_at"] == first


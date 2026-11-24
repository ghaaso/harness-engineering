from datetime import date, datetime, timezone

from clinic_lite import appointments, scheduling
from conftest import NOW, weekday_hours

UTC = timezone.utc


def doctor_in(conn, name, tz):
    row = scheduling.create_doctor(conn, name, tz=tz, fee_paise=300_000)
    weekday_hours(conn, row["id"])
    return row

def test_a_los_angeles_doctors_late_morning_can_be_booked(conn, patient):
    doctor = doctor_in(conn, "Dr Maria Lopez", "America/Los_Angeles")
    late_morning = datetime(2026, 3, 3, 19, 0, tzinfo=UTC)  # Tuesday 11:00 in Los Angeles
    visit = appointments.book(conn, patient["id"], doctor["id"], late_morning, now=NOW)
    assert visit["starts_at"] == late_morning


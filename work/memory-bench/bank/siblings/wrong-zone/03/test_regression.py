from datetime import date, datetime, timezone

from clinic_lite import appointments, scheduling
from conftest import NOW, weekday_hours

UTC = timezone.utc


def doctor_in(conn, name, tz):
    row = scheduling.create_doctor(conn, name, tz=tz, fee_paise=300_000)
    weekday_hours(conn, row["id"])
    return row

def test_a_los_angeles_doctors_tuesday_lists_the_whole_morning(conn, patient, other_patient):
    doctor = doctor_in(conn, "Dr Maria Lopez", "America/Los_Angeles")
    early = datetime(2026, 3, 3, 17, 0, tzinfo=UTC)  # Tuesday 09:00 in Los Angeles
    late = datetime(2026, 3, 3, 19, 30, tzinfo=UTC)  # Tuesday 11:30 in Los Angeles
    appointments.book(conn, patient["id"], doctor["id"], early, now=NOW)
    appointments.book(conn, other_patient["id"], doctor["id"], late, now=NOW)
    day = appointments.day_schedule(conn, doctor["id"], date(2026, 3, 3))
    assert [a["starts_at"] for a in day] == [early, late]


from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, scheduling
from conftest import NOW, weekday_hours

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def second_doctor(conn):
    row = scheduling.create_doctor(conn, "Dr Bilal Shah", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, row["id"])
    return row

def test_two_patients_can_be_seen_at_nine_by_different_doctors(conn, doctor, patient, other_patient):
    other = second_doctor(conn)
    appointments.book(conn, other_patient["id"], other["id"], SLOT, now=NOW)
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert visit["doctor_id"] == doctor["id"]


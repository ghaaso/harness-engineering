from datetime import datetime, timedelta, timezone

from clinic_lite import appointments
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def booked(conn, doctor, patient):
    return appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)

def test_a_patient_fifty_minutes_early_can_check_in(conn, doctor, patient):
    visit = booked(conn, doctor, patient)
    assert appointments.check_in(conn, visit["id"], now=SLOT - timedelta(minutes=50))["status"] == "checked_in"


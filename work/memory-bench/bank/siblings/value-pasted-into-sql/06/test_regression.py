from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_cancel_reason_is_kept_as_typed(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    done = appointments.cancel(conn, visit["id"], reason="patient's car broke down", now=NOW)
    assert (done["status"], done["cancel_reason"]) == ("cancelled", "patient's car broke down")


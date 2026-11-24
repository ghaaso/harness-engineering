from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, imports, reminders, staff
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_visit_too_close_for_a_reminder_is_left_out(conn, doctor, patient, other_patient):
    soon = SLOT - timedelta(minutes=30)
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=soon)
    appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(days=1), now=soon)
    assert reminders.plan(conn, now=soon) == 1


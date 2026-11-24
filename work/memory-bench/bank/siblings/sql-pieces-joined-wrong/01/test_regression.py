from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, patients, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_new_phone_and_email_are_saved_together(conn, patient):
    updated = patients.update_contact(conn, patient["id"], phone="0333-5551234", email="hamza@example.com")
    assert (updated["phone"], updated["email"]) == ("+923335551234", "hamza@example.com")


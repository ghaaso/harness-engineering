from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, patients, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_full_name_finds_the_patient(conn, patient, other_patient):
    assert [p["full_name"] for p in patients.search(conn, "hamza ali")] == ["Hamza Ali"]


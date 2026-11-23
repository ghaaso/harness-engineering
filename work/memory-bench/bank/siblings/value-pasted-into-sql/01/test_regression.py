from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_name_with_an_apostrophe_is_kept_as_typed(conn):
    fatima = patients.register(conn, "Fatima D'Souza", phone="0300-1234567", now=NOW)
    assert fatima["full_name"] == "Fatima D'Souza"
    assert [p["id"] for p in patients.find_by_phone(conn, "0300 1234567")] == [fatima["id"]]


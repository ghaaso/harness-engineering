from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_search_finds_a_name_with_an_apostrophe_and_nothing_else(conn):
    fatima = patients.register(conn, "Fatima D'Souza", now=NOW)
    patients.register(conn, "Hamza Ali", now=NOW)
    assert [p["id"] for p in patients.search(conn, "d'souza")] == [fatima["id"]]
    assert patients.search(conn, "x' OR 'a'='a") == []


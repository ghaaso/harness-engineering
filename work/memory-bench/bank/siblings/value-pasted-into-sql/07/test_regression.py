from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_importing_a_name_with_an_apostrophe_registers_it_once(conn):
    text = "name,phone\nFatima D'Souza,0300-1234567\n"
    assert imports.import_patients(conn, text, filename="old-system.csv", now=NOW)["created"] == 1
    again = imports.import_patients(conn, text + "\n", filename="old-system-2.csv", now=NOW)
    assert (again["created"], [s["reason"] for s in again["skipped"]]) == (0, ["already registered"])
    assert [p["full_name"] for p in patients.find_by_phone(conn, "0300-1234567")] == ["Fatima D'Souza"]


from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, imports, reminders, staff
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_patient_without_a_date_of_birth_is_imported(conn):
    report = imports.import_patients(conn, "name,phone\nZainab Bibi,0300-1112233\n", filename="old.csv", now=NOW)
    assert (report["created"], report["errors"]) == (1, [])


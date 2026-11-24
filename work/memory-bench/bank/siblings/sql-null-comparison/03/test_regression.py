from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_patient_with_no_phone_is_not_imported_twice(conn):
    patients.register(conn, "Zainab Bibi", date_of_birth=date(1950, 6, 1), now=NOW)
    report = imports.import_patients(conn, "name,date_of_birth\nZainab Bibi,01/06/1950\n", filename="old.csv", now=NOW)
    assert (report["created"], [s["reason"] for s in report["skipped"]]) == (0, ["already registered"])
    assert conn.execute("SELECT count(*) AS n FROM patients").fetchone()["n"] == 1


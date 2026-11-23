from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, paise=80_000):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=paise, taxable=False)
    return billing.issue(conn, invoice["id"], now=NOW)

def test_a_patient_is_found_by_the_phone_they_registered_with(conn):
    hamza = patients.register(conn, "Hamza Ali", phone="0300-1234567", email="hamza@example.com", now=NOW)
    assert [p["id"] for p in patients.find_by_phone(conn, "0300 123 4567")] == [hamza["id"]]
    assert (hamza["phone"], hamza["email"]) == ("+923001234567", "hamza@example.com")


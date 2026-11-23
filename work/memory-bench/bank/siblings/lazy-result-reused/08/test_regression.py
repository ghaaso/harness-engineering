from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reports, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, at):
    invoice = billing.open_invoice(conn, patient["id"], now=at)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, invoice["id"], now=at)

def test_new_patients_in_an_import_are_registered(conn, patient):
    text = "name,phone\nHamza Ali,0300-1234567\nRabia Anwar,0301-2223334\n"
    report = imports.import_patients(conn, text, filename="old-system.csv", now=NOW)
    assert (report["created"], [s["line"] for s in report["skipped"]]) == (1, [2])


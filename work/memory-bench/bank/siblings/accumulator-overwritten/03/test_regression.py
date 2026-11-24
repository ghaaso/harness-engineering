from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports
from conftest import NOW

UTC = timezone.utc
MONDAY = date(2026, 3, 2)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_unpaid_bills_add_up_in_their_age_band(conn, patient, other_patient):
    invoice(conn, patient, 150_000)
    invoice(conn, other_patient, 250_000)
    report = reports.outstanding(conn, date(2026, 3, 10))
    assert (report["buckets"]["current"], report["total_paise"]) == (400_000, 400_000)


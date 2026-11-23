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

def test_the_days_takings_hold_its_payments(conn, patient):
    invoice = issued_invoice(conn, patient)
    billing.record_payment(conn, invoice["id"], 50_000, method="card", reference="4417", now=NOW)
    takings = reports.daily_takings(conn, date(2026, 3, 2))
    assert (takings["payments_paise"], takings["by_method"]["card"]) == (50_000, 50_000)


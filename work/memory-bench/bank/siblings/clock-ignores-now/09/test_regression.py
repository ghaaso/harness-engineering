from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_payment_counts_in_the_takings_of_its_day(conn, patient):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    billing.issue(conn, invoice["id"], now=NOW)
    billing.record_payment(conn, invoice["id"], 80_000, method="cash", now=NOW)
    assert reports.daily_takings(conn, date(2026, 3, 2))["payments_paise"] == 80_000


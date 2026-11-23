from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_an_invoice_issued_on_new_years_eve_takes_that_year(conn, patient):
    eve = datetime(2025, 12, 31, 5, 0, tzinfo=UTC)  # 10:00 in Karachi
    invoice = billing.open_invoice(conn, patient["id"], now=eve)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    issued = billing.issue(conn, invoice["id"], now=eve)
    assert (issued["number"], issued["due_on"]) == ("INV-2025-00001", date(2026, 1, 14))


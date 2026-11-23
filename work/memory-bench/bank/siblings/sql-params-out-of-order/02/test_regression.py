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

def test_a_line_keeps_its_quantity_and_unit_price(conn, patient):
    billing.create_service(conn, "INJ-B12", "Vitamin B12 injection", price_paise=45_000, taxable=False)
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    invoice = billing.add_line(conn, invoice["id"], service_code="INJ-B12", quantity=3)
    line = invoice["lines"][0]
    assert (line["quantity"], line["unit_paise"], invoice["total_paise"]) == (3, 45_000, 135_000)


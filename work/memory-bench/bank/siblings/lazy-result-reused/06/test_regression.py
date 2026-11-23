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

def test_a_discounted_invoice_adds_up(conn, patient):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000)
    invoice = billing.set_discount(conn, invoice["id"], 1000)
    figures = (invoice["subtotal_paise"], invoice["discount_paise"], invoice["tax_paise"], invoice["total_paise"])
    assert figures == (80_000, 8_000, 10_800, 82_800)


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

def test_part_of_a_payment_is_refunded(conn, patient):
    invoice = issued_invoice(conn, patient)
    paid = billing.record_payment(conn, invoice["id"], 80_000, method="cash", now=NOW)
    back = billing.refund(conn, paid["id"], 20_000, reason="dressing not used", now=NOW)
    assert (back["amount_paise"], back["refund_of"]) == (20_000, paid["id"])
    assert billing.get(conn, invoice["id"])["paid_paise"] == 60_000


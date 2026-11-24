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

def test_part_of_a_payment_can_be_given_back(conn, patient):
    bill = invoice(conn, patient, 300_000)
    paid = billing.record_payment(conn, bill["id"], 300_000, method="cash", now=NOW)
    back = billing.refund(conn, paid["id"], 100_000, reason="charged twice for the dressing", now=NOW)
    assert back["amount_paise"] == 100_000
    assert billing.get(conn, bill["id"])["paid_paise"] == 200_000


from datetime import date

import pytest

from clinic_lite import billing, reports
from conftest import NOW

MONDAY = date(2026, 3, 2)


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Surgery package", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_big_days_takings_add_up(conn, patient):
    bill = invoice(conn, patient, 3_000_000_000)
    for n in range(3):
        billing.record_payment(conn, bill["id"], 1_000_000_000, method="bank", reference=f"TT-{n}", now=NOW)
    takings = reports.daily_takings(conn, MONDAY)
    assert takings["payments_paise"] == 3_000_000_000
    assert type(takings["payments_paise"]) is int


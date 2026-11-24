from datetime import date

import pytest

from clinic_lite import billing, reports
from conftest import NOW

MONDAY = date(2026, 3, 2)


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Surgery package", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_large_unpaid_bill_shows_in_the_balance(conn, patient):
    invoice(conn, patient, 2_500_000_000)
    assert billing.patient_balance(conn, patient["id"]) == 2_500_000_000


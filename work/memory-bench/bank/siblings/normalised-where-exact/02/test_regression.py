import pytest

from clinic_lite import billing, imports, staff
from clinic_lite.errors import Unauthorized
from conftest import NOW

def test_two_payments_whose_keys_differ_in_case_are_both_taken(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=300_000, taxable=False)
    bill = billing.issue(conn, draft["id"], now=NOW)
    first = billing.record_payment(conn, bill["id"], 100_000, method="card", reference="7Qx2", key="7Qx2", now=NOW)
    second = billing.record_payment(conn, bill["id"], 100_000, method="card", reference="7QX2", key="7QX2", now=NOW)
    assert (second["id"] != first["id"], billing.get(conn, bill["id"])["paid_paise"]) == (True, 200_000)


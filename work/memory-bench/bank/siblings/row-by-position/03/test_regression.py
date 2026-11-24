import pytest

from clinic_lite import billing, imports
from conftest import NOW


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_patients_balance_is_what_they_still_owe(conn, patient):
    bill = invoice(conn, patient, 300_000)
    billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)
    assert billing.patient_balance(conn, patient["id"]) == 200_000


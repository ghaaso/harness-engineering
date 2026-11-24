import pytest

from clinic_lite import billing, imports
from conftest import NOW


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_invoices_are_numbered_in_order(conn, patient):
    first, second = invoice(conn, patient, 100_000), invoice(conn, patient, 200_000)
    assert (first["number"], second["number"]) == ("INV-2026-00001", "INV-2026-00002")


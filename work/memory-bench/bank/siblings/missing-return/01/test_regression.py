from clinic_lite import billing, patients, staff
from conftest import MANAGER_PIN, NOW

def test_an_issued_invoice_gets_its_number(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    bill = billing.issue(conn, draft["id"], now=NOW)
    assert (bill["number"], bill["status"]) == ("INV-2026-00001", "issued")


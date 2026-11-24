from clinic_lite import billing, money
from conftest import NOW

def test_tax_on_two_small_lines(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Gauze", unit_paise=1_003)
    bill = billing.add_line(conn, draft["id"], description="Tape", unit_paise=1_003)
    assert (bill["tax_paise"], bill["total_paise"]) == (301, 2_307)


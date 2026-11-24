from clinic_lite import billing, money
from conftest import NOW

def test_a_ten_percent_discount_on_two_lines(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=1_005, taxable=False)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=1_005, taxable=False)
    bill = billing.set_discount(conn, draft["id"], 1_000, now=NOW)
    assert (bill["discount_paise"], bill["total_paise"]) == (201, 1_809)


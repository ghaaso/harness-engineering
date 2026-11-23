from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_service_added_in_lower_case_is_on_the_price_list(conn):
    billing.create_service(conn, "us-abdomen", "Ultrasound, abdomen", price_paise=350_000)
    assert billing.get_service(conn, "US-ABDOMEN")["price_paise"] == 350_000


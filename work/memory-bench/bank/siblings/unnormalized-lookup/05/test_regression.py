from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_service_code_is_found_however_the_desk_types_it(conn, patient):
    billing.create_service(conn, "LAB-CBC", "Complete blood count", price_paise=150_000)
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    for typed in ("lab-cbc", "LAB-CBC "):
        billing.add_line(conn, draft["id"], service_code=typed)
    assert billing.get(conn, draft["id"])["subtotal_paise"] == 300_000


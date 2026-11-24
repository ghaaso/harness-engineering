from clinic_lite import billing, patients, staff
from conftest import MANAGER_PIN, NOW

def test_a_new_email_is_saved_and_shown(conn, patient):
    updated = patients.update_contact(conn, patient["id"], email="Hamza.Ali@Example.com")
    assert (updated["email"], updated["phone"]) == ("hamza.ali@example.com", "+923001234567")


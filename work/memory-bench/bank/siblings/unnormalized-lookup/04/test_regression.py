from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_patient_registered_with_a_spaced_number_is_found_by_it(conn):
    new = patients.register(conn, "Zara Sheikh", phone="0321 765 4321", now=NOW)
    assert [p["id"] for p in patients.find_by_phone(conn, "+92 321 7654321")] == [new["id"]]


from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_family_is_found_by_the_number_as_the_desk_types_it(conn, patient):
    sister = patients.register(conn, "Hina Ali", phone="+92 300 1234567", now=NOW)
    assert [p["id"] for p in patients.find_by_phone(conn, "0300-1234567")] == [patient["id"], sister["id"]]


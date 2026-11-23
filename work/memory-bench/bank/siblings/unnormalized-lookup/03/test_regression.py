from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_changed_number_finds_the_patient(conn, patient):
    patients.update_contact(conn, patient["id"], phone="0333-555 0101")
    assert [p["id"] for p in patients.find_by_phone(conn, "+923335550101")] == [patient["id"]]


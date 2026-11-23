from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_record_number_finds_the_patient_however_it_was_typed(conn, patient):
    assert patients.search(conn, patient["mrn"].lower()) == [patient]
    assert patients.by_mrn(conn, f" {patient['mrn']}\n")["id"] == patient["id"]


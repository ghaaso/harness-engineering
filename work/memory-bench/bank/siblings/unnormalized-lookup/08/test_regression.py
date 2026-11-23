from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_patient_imported_again_in_capitals_is_already_registered(conn):
    patients.register(conn, "Ayesha bint Khalid", phone="0300-7654321", now=NOW)
    report = imports.import_patients(conn, "name,phone\nAYESHA BINT KHALID,0300 7654321\n", filename="old.csv", now=NOW)
    assert (report["created"], report["skipped"]) == (0, [{"line": 2, "reason": "already registered"}])


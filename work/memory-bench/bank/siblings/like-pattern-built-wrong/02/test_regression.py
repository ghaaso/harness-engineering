from clinic_lite import patients

def test_a_name_typed_surname_first_finds_the_patient(conn, patient, other_patient):
    assert [p["full_name"] for p in patients.search(conn, "ali hamza")] == ["Hamza Ali"]


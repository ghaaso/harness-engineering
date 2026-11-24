from clinic_lite import patients

def test_a_surname_alone_finds_the_patient(conn, patient, other_patient):
    assert [p["full_name"] for p in patients.search(conn, "Ali")] == ["Hamza Ali"]


from clinic_lite import patients

def test_part_of_a_first_name_finds_the_patient(conn, patient, other_patient):
    assert [p["full_name"] for p in patients.search(conn, "amz")] == ["Hamza Ali"]


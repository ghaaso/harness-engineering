from datetime import date

from clinic_lite import patients, scheduling
from conftest import NOW

TUESDAY = date(2026, 3, 3)

def test_a_blank_phone_clears_the_number(conn, patient):
    cleared = patients.update_contact(conn, patient["id"], phone="")
    assert cleared["phone"] is None


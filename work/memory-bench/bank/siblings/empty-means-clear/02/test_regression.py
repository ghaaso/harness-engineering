from datetime import date

from clinic_lite import patients, scheduling
from conftest import NOW

TUESDAY = date(2026, 3, 3)

def test_a_blank_email_clears_the_address(conn):
    hamza = patients.register(conn, "Hamza Ali", phone="0300-1234567", email="hamza@example.com", now=NOW)
    cleared = patients.update_contact(conn, hamza["id"], email="")
    assert (cleared["email"], cleared["phone"]) == (None, "+923001234567")


from datetime import date

from clinic_lite import patients, scheduling
from conftest import NOW

TUESDAY = date(2026, 3, 3)

def test_an_empty_list_makes_tuesday_a_day_off(conn, doctor):
    scheduling.set_working_hours(conn, doctor["id"], TUESDAY.weekday(), [])
    assert scheduling.available_slots(conn, doctor["id"], TUESDAY, now=NOW) == []


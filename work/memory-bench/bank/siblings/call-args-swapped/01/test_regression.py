from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reports, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)

def test_a_held_slot_is_neither_offered_nor_bookable(conn, doctor, patient, other_patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert SLOT not in scheduling.available_slots(conn, doctor["id"], TUESDAY, now=NOW)
    with pytest.raises(Conflict):
        appointments.book(conn, other_patient["id"], doctor["id"], SLOT, now=NOW)


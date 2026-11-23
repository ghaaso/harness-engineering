from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, scheduling, staff
from clinic_lite.errors import NotFound
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
MISSING = 404

def test_booking_for_an_unknown_patient_is_not_found(conn, doctor):
    with pytest.raises(NotFound):
        appointments.book(conn, MISSING, doctor["id"], SLOT, now=NOW)
    assert scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=NOW)[0] == SLOT


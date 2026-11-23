from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, scheduling, staff
from clinic_lite.errors import NotFound
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
MISSING = 404

def test_slots_for_an_unknown_doctor_are_not_found(conn):
    with pytest.raises(NotFound):
        scheduling.available_slots(conn, MISSING, date(2026, 3, 3), now=NOW)


from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_slot_45_minutes_away_is_offered(conn, doctor):
    free = scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=SLOT - timedelta(minutes=45))
    assert free[:2] == [SLOT, SLOT + timedelta(minutes=15)]


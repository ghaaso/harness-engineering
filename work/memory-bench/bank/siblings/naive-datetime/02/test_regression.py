from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_time_off_without_a_time_zone_is_refused(conn, doctor):
    with pytest.raises(ValidationError):
        scheduling.add_time_off(conn, doctor["id"], datetime(2026, 3, 3, 9, 0), datetime(2026, 3, 3, 11, 0), "dentist")
    assert scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=NOW)[0] == SLOT


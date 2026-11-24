from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_after_five_wrong_pins_even_the_right_one_waits_a_quarter_hour(conn, manager):
    for _ in range(4):
        with pytest.raises(Unauthorized):
            staff.verify(conn, manager["id"], "1357", now=NOW)
    with pytest.raises(Locked):
        staff.verify(conn, manager["id"], "1357", now=NOW)
    with pytest.raises(Locked):
        staff.verify(conn, manager["id"], MANAGER_PIN, now=NOW + timedelta(minutes=1))
    assert staff.verify(conn, manager["id"], MANAGER_PIN, now=NOW + timedelta(minutes=16))["failed_attempts"] == 0


from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_time_off_reads_back_as_it_was_set(conn, doctor, patient):
    off = scheduling.add_time_off(conn, doctor["id"], SLOT, SLOT + timedelta(hours=1), "dentist")
    assert (off["starts_at"], off["ends_at"]) == (SLOT, SLOT + timedelta(hours=1))
    with pytest.raises(Conflict):
        appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(minutes=30), now=NOW)


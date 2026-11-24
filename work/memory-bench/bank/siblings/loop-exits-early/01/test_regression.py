from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, reports, scheduling
from conftest import NOW

UTC = timezone.utc
TUESDAY = date(2026, 3, 3)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_doctor_with_a_split_day_offers_the_afternoon_too(conn, doctor):
    scheduling.set_working_hours(conn, doctor["id"], 1, [(time(9), time(10)), (time(15), time(16))])
    slots = scheduling.available_slots(conn, doctor["id"], TUESDAY, now=NOW)
    assert len(slots) == 8
    assert slots[4] == datetime(2026, 3, 3, 10, 0, tzinfo=UTC)  # 15:00 in Karachi


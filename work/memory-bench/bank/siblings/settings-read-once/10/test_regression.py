from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_booking_horizon_follows_the_setting(conn, doctor, monkeypatch):
    friday = date(2026, 3, 13)  # 11 days after NOW
    monkeypatch.setenv("CLINIC_BOOKING_HORIZON_DAYS", "7")
    assert scheduling.available_slots(conn, doctor["id"], friday, now=NOW) == []
    monkeypatch.setenv("CLINIC_BOOKING_HORIZON_DAYS", "14")
    assert len(scheduling.available_slots(conn, doctor["id"], friday, now=NOW)) == 16


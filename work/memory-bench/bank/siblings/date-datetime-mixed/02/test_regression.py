from datetime import date, datetime, timezone

import pytest

from clinic_lite import imports, patients, scheduling

UTC = timezone.utc
JUST_AFTER_MIDNIGHT = datetime(2026, 3, 2, 20, 0, tzinfo=UTC)  # 01:00 on Tuesday 3 March in Karachi

def test_the_last_bookable_day_counts_from_the_clinics_today(conn, doctor, monkeypatch):
    monkeypatch.setenv("CLINIC_BOOKING_HORIZON_DAYS", "7")
    slots = scheduling.available_slots(conn, doctor["id"], date(2026, 3, 10), now=JUST_AFTER_MIDNIGHT)
    assert slots[:1] == [datetime(2026, 3, 10, 4, 0, tzinfo=UTC)]


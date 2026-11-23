from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_locked_pin_opens_again_after_its_quarter_hour(conn, monkeypatch):
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "1")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "5555", now=NOW)
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "7391", now=NOW + timedelta(minutes=10))
    assert staff.verify(conn, desk["id"], "7391", now=NOW + timedelta(minutes=16))["failed_attempts"] == 0


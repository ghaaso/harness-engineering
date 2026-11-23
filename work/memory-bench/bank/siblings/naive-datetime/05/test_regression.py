from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_locked_pin_stays_locked_for_its_quarter_hour(conn, monkeypatch):
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "1")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    at_desk = NOW.astimezone(KARACHI)  # the desk screen sends its own local time
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "5555", now=at_desk)
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "7391", now=at_desk + timedelta(minutes=5))


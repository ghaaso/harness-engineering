from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing
from clinic_lite.config import get_settings
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_clinic_can_turn_off_rescheduling(conn, doctor, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_MAX_RESCHEDULES", "0")
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(Conflict):
        appointments.reschedule(conn, visit["id"], SLOT + timedelta(minutes=30), now=NOW)


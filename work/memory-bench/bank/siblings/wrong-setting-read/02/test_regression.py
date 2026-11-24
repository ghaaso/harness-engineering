from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders
from clinic_lite.errors import ValidationError
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_30_minute_no_show_grace_is_followed(conn, doctor, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_NO_SHOW_GRACE_MINUTES", "30")
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(ValidationError):
        appointments.mark_no_show(conn, visit["id"], now=SLOT + timedelta(minutes=20))
    assert appointments.mark_no_show(conn, visit["id"], now=SLOT + timedelta(minutes=30))["status"] == "no_show"


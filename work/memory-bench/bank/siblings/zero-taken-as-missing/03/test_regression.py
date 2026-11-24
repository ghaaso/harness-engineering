from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing
from clinic_lite.config import get_settings
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_quiet_hours_can_end_at_midnight(monkeypatch):
    monkeypatch.setenv("CLINIC_QUIET_END_HOUR", "0")
    assert get_settings().quiet_end_hour == 0


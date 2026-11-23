from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_blank_time_zone_setting_means_karachi(monkeypatch):
    monkeypatch.setenv("CLINIC_TZ", "")
    evening = datetime(2026, 3, 2, 20, 0, tzinfo=UTC)
    assert patients.clinic_today(evening) == date(2026, 3, 3)


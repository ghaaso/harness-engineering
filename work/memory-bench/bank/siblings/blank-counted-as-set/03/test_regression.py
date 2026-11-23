from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

@pytest.mark.parametrize("default", [True, False])
def test_a_blank_switch_means_its_default(monkeypatch, default):
    monkeypatch.setenv("CLINIC_SEND_SMS", "")
    assert env_bool("CLINIC_SEND_SMS", default) is default


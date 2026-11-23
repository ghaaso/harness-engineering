from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

@pytest.mark.parametrize("blank", ["", "   "])
def test_a_blank_lock_time_means_the_default_quarter_hour(conn, monkeypatch, blank):
    monkeypatch.setenv("CLINIC_PIN_LOCK_MINUTES", blank)
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "1")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    with pytest.raises(Locked, match="after 08:15"):
        staff.verify(conn, desk["id"], "5555", now=NOW)


from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_number_of_pin_tries_follows_the_setting(conn, monkeypatch):
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    for tries in ("2", "3"):
        monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", tries)
        with pytest.raises(Unauthorized, match="1 tries left"):
            staff.verify(conn, desk["id"], "5555", now=NOW)


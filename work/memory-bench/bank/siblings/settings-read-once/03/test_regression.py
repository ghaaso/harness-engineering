from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_no_show_grace_follows_the_setting(conn, doctor, patient, other_patient, monkeypatch):
    first = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    second = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    monkeypatch.setenv("CLINIC_NO_SHOW_GRACE_MINUTES", "5")
    assert appointments.mark_no_show(conn, first["id"], now=SLOT + timedelta(minutes=6))["status"] == "no_show"
    monkeypatch.setenv("CLINIC_NO_SHOW_GRACE_MINUTES", "30")
    with pytest.raises(ValidationError):
        appointments.mark_no_show(conn, second["id"], now=SLOT + timedelta(minutes=35))


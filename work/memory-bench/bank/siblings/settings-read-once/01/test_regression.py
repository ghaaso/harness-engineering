from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_late_cancel_window_follows_the_setting(conn, doctor, patient, other_patient, monkeypatch):
    first = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    second = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    monkeypatch.setenv("CLINIC_LATE_CANCEL_HOURS", "48")
    assert appointments.cancel(conn, first["id"], reason="travelling", now=NOW)["late_cancel"] is True
    monkeypatch.setenv("CLINIC_LATE_CANCEL_HOURS", "6")
    at = SLOT - timedelta(hours=12)
    assert appointments.cancel(conn, second["id"], reason="unwell", now=at)["late_cancel"] is False


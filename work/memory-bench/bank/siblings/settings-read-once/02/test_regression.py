from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_reschedule_limit_follows_the_setting(conn, doctor, patient, monkeypatch):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    monkeypatch.setenv("CLINIC_MAX_RESCHEDULES", "3")
    for hours in (1, 2, 3):
        visit = appointments.reschedule(conn, visit["id"], SLOT + timedelta(hours=hours), now=NOW)
    monkeypatch.setenv("CLINIC_MAX_RESCHEDULES", "4")
    assert appointments.reschedule(conn, visit["id"], SLOT + timedelta(minutes=15), now=NOW)["reschedule_count"] == 4


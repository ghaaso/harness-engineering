from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_reminder_is_planned_a_day_ahead(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert reminders.plan(conn, now=NOW) == 1
    planned = conn.execute("SELECT send_at FROM reminders").fetchall()
    assert [row["send_at"] for row in planned] == [SLOT - timedelta(hours=24)]


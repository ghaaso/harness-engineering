from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, reports, scheduling
from conftest import NOW

UTC = timezone.utc
TUESDAY = date(2026, 3, 3)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_planning_covers_every_booked_visit(conn, doctor, patient, other_patient):
    for who, at in ((patient, SLOT), (other_patient, SLOT + timedelta(minutes=15))):
        appointments.book(conn, who["id"], doctor["id"], at, now=NOW)
    assert reminders.plan(conn, now=NOW) == 2
    assert conn.execute("SELECT count(DISTINCT appointment_id) AS n FROM reminders").fetchone()["n"] == 2


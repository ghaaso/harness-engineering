from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_upcoming_lists_only_what_is_still_ahead(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    later = appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(days=2), now=NOW)
    ahead = appointments.upcoming_for_patient(conn, patient["id"], now=SLOT + timedelta(hours=1))
    assert [a["id"] for a in ahead] == [later["id"]]


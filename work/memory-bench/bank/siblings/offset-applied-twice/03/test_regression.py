from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_no_show_can_be_marked_twenty_minutes_after_the_start(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert appointments.mark_no_show(conn, visit["id"], now=SLOT + timedelta(minutes=20))["status"] == "no_show"


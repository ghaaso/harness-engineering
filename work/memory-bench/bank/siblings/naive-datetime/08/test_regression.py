from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_planned_reminder_goes_out(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert reminders.plan(conn, now=NOW) == 1
    sent = []
    counts = reminders.send_due(conn, lambda channel, to, body: sent.append(to), now=datetime(2026, 3, 2, 5, 0, tzinfo=UTC))
    assert (counts["sent"], counts["skipped"], sent) == (1, 0, [patient["phone"]])


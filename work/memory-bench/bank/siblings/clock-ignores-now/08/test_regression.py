from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_due_reminder_is_sent_and_stamped(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    sent = []
    at = SLOT - timedelta(hours=23)  # Monday 10:00 in Karachi
    counts = reminders.send_due(conn, lambda channel, to, body: sent.append(to), now=at)
    row = conn.execute("SELECT sent_at FROM reminders").fetchone()
    assert (counts["sent"], sent, row["sent_at"]) == (1, [patient["phone"]], at)


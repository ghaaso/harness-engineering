from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, patients, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_due_reminder_is_sent(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    outbox = []
    counts = reminders.send_due(conn, lambda channel, to, body: outbox.append(to), now=NOW + timedelta(hours=2))
    assert (counts["sent"], outbox) == (1, ["+923001234567"])


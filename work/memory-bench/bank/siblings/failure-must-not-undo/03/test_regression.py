from datetime import datetime, timedelta, timezone

import psycopg
import pytest

from clinic_lite import appointments, billing, reminders, staff
from clinic_lite.errors import Unauthorized
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


class FailOn:
    """A connection that loses the server when it sends the statement holding `marker`, after `skip` of them."""

    def __init__(self, conn, marker, skip=0):
        self.conn, self.marker, self.skip = conn, marker, skip

    def execute(self, query, *args, **kwargs):
        if self.marker in str(query):
            self.skip -= 1
            if self.skip == -1:
                raise psycopg.OperationalError("server closed the connection unexpectedly")
        return self.conn.execute(query, *args, **kwargs)

    def __getattr__(self, name):
        return getattr(self.conn, name)

def test_a_reminder_already_sent_stays_sent_when_the_next_one_fails(conn, doctor, patient, other_patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    reminders.plan(conn, now=NOW)
    outbox = []
    with pytest.raises(psycopg.OperationalError):
        reminders.send_due(FailOn(conn, "UPDATE reminders", skip=1), lambda channel, to, body: outbox.append(to),
                           now=NOW + timedelta(hours=2))
    statuses = [row["status"] for row in conn.execute("SELECT status FROM reminders ORDER BY send_at, id")]
    assert (statuses, len(outbox)) == (["sent", "pending"], 2)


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

def test_a_wrong_pin_is_counted(conn):
    desk = staff.create(conn, "Imran Qureshi", role="desk", pin="7391")
    with pytest.raises(Unauthorized):
        staff.verify(conn, desk["id"], "0000", now=NOW)
    assert staff.get(conn, desk["id"])["failed_attempts"] == 1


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

def test_a_wrong_manager_pin_on_a_big_discount_is_counted(conn, patient, manager):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=300_000, taxable=False)
    with pytest.raises(Unauthorized):
        billing.set_discount(conn, draft["id"], 2_000, approver_id=manager["id"], approver_pin="1357", now=NOW)
    assert staff.get(conn, manager["id"])["failed_attempts"] == 1


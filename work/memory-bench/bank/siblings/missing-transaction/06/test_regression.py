from datetime import date, datetime, time, timedelta, timezone

import psycopg
import pytest

from clinic_lite import appointments, billing, imports, scheduling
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


def count(conn, table):
    return conn.execute(f"SELECT count(*) AS n FROM {table}").fetchone()["n"]


def draft(conn, patient):
    opened = billing.open_invoice(conn, patient["id"], now=NOW)
    return billing.add_line(conn, opened["id"], description="Dressing", unit_paise=150_000, taxable=False)


def issued(conn, patient):
    return billing.issue(conn, draft(conn, patient)["id"], now=NOW)


def completed(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.check_in(conn, visit["id"], now=SLOT - timedelta(minutes=5))
    return appointments.complete(conn, visit["id"], now=SLOT + timedelta(minutes=10))

def test_a_line_cut_off_half_way_is_not_on_the_invoice(conn, patient):
    bill = draft(conn, patient)
    with pytest.raises(psycopg.OperationalError):
        billing.add_line(FailOn(conn, "UPDATE invoices SET subtotal_paise"), bill["id"],
                         description="Bandage", unit_paise=20_000, taxable=False)
    after = billing.get(conn, bill["id"])
    assert ([line["description"] for line in after["lines"]], after["total_paise"]) == (["Dressing"], 150_000)


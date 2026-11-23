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

def test_hours_cut_off_half_way_stay_as_they_were(conn, doctor):
    with pytest.raises(psycopg.OperationalError):
        scheduling.set_working_hours(FailOn(conn, "INSERT INTO working_hours", skip=1), doctor["id"], 0,
                                     [(time(9), time(11)), (time(14), time(17))])
    assert len(scheduling.slot_starts(conn, doctor, date(2026, 3, 9))) == 16  # a Monday, 09:00-13:00


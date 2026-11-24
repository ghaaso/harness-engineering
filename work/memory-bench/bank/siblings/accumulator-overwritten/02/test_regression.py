from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports
from conftest import NOW

UTC = timezone.utc
MONDAY = date(2026, 3, 2)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_planning_counts_a_reminder_for_each_channel(conn, doctor):
    both = patients.register(conn, "Sana Iqbal", phone="0321-7654321", email="sana@example.com", now=NOW)
    appointments.book(conn, both["id"], doctor["id"], SLOT, now=NOW)
    assert reminders.plan(conn, now=NOW) == 2
    assert conn.execute("SELECT count(*) AS n FROM reminders").fetchone()["n"] == 2


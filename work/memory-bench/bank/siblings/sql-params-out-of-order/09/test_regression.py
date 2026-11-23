from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, paise=80_000):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=paise, taxable=False)
    return billing.issue(conn, invoice["id"], now=NOW)

def test_a_planned_reminder_goes_out_a_day_ahead(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    sent = []
    counts = reminders.send_due(conn, lambda channel, to, body: sent.append(to), now=SLOT - timedelta(hours=23))
    assert (counts["sent"], sent) == (1, [patient["phone"]])


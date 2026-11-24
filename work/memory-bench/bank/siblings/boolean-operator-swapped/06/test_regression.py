from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, patients, reminders, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_no_reminder_goes_out_for_a_cancelled_visit(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    appointments.cancel(conn, visit["id"], reason="feeling better", now=NOW)
    sent = []
    counts = reminders.send_due(conn, lambda *message: sent.append(message), now=NOW + timedelta(hours=2))
    assert (sent, counts["skipped"]) == ([], 1)


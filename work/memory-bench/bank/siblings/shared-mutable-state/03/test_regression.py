from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reminders, reports
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_second_run_with_nothing_due_reports_nothing(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    later = NOW + timedelta(hours=2)  # Monday 10:00 in Karachi
    assert reminders.send_due(conn, lambda *message: None, now=later)["sent"] == 1
    assert reminders.send_due(conn, lambda *message: None, now=later) == {"sent": 0, "skipped": 0, "retry": 0, "failed": 0}


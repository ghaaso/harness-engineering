from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reminders, reports, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)


def booked(conn, doctor, patient, at=SLOT):
    return appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)


def checked_in(conn, doctor, patient, at=SLOT):
    visit = booked(conn, doctor, patient, at)
    return appointments.check_in(conn, visit["id"], now=at - timedelta(minutes=50))


def cancelled(conn, doctor, patient, at=SLOT):
    visit = booked(conn, doctor, patient, at)
    return appointments.cancel(conn, visit["id"], reason="travelling", now=NOW)


def invoice(conn, patient, amount, *, issue=True):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW) if issue else billing.get(conn, draft["id"])

def test_unpaid_invoices_leave_out_drafts_and_void_ones(conn, patient, other_patient):
    owed = invoice(conn, patient, 100_000)
    invoice(conn, other_patient, 40_000, issue=False)
    billing.void(conn, invoice(conn, other_patient, 70_000)["id"], reason="duplicate", now=NOW)
    report = reports.outstanding(conn, date(2026, 3, 20))
    assert [row["id"] for row in report["invoices"]] == [owed["id"]]
    assert report["total_paise"] == 100_000


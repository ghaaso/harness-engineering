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

def test_a_visit_can_be_billed_again_once_its_invoice_is_void(conn, doctor, patient):
    visit = checked_in(conn, doctor, patient)
    appointments.complete(conn, visit["id"], now=SLOT + timedelta(minutes=10))
    first = billing.bill_appointment(conn, visit["id"], now=SLOT + timedelta(minutes=11))
    with pytest.raises(Conflict):
        billing.bill_appointment(conn, visit["id"], now=SLOT + timedelta(minutes=12))
    billing.void(conn, first["id"], reason="wrong fee", now=SLOT + timedelta(minutes=13))
    assert billing.bill_appointment(conn, visit["id"], now=SLOT + timedelta(minutes=14))["total_paise"] == 200_000


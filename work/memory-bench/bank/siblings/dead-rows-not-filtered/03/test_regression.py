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

def test_a_patient_can_take_a_cancelled_time_with_another_doctor(conn, doctor, patient):
    other = scheduling.create_doctor(conn, "Dr Imran Malik", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, other["id"])
    cancelled(conn, doctor, patient, SLOT)
    assert appointments.book(conn, patient["id"], other["id"], SLOT, now=NOW)["doctor_id"] == other["id"]
    waiting = checked_in(conn, doctor, patient, SLOT + timedelta(minutes=30))
    with pytest.raises(Conflict):
        appointments.book(conn, patient["id"], other["id"], waiting["starts_at"], now=SLOT - timedelta(minutes=10))


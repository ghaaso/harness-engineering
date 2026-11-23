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

def test_a_doctors_day_counts_the_slots_patients_used(conn, doctor, patient, other_patient):
    cancelled(conn, doctor, patient, SLOT)
    seen = checked_in(conn, doctor, other_patient, SLOT)
    appointments.complete(conn, seen["id"], now=SLOT + timedelta(minutes=10))
    missed = booked(conn, doctor, patient, SLOT + timedelta(minutes=15))
    appointments.mark_no_show(conn, missed["id"], now=SLOT + timedelta(minutes=40))
    day = reports.doctor_day(conn, doctor["id"], TUESDAY)
    assert (day["slots"], day["completed"], day["no_show"], day["cancelled"]) == (16, 1, 1, 1)
    assert day["utilisation_bps"] == 1250


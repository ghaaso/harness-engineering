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

def test_time_off_lists_only_the_visits_still_to_be_seen(conn, doctor, patient, other_patient):
    cancelled(conn, doctor, patient, SLOT)
    waiting = checked_in(conn, doctor, patient, SLOT + timedelta(minutes=15))
    soon = booked(conn, doctor, other_patient, SLOT + timedelta(minutes=30))
    off = scheduling.add_time_off(conn, doctor["id"], SLOT, SLOT + timedelta(hours=1), "called to surgery")
    assert [a["id"] for a in scheduling.clashes_with_time_off(conn, off["id"])] == [waiting["id"], soon["id"]]


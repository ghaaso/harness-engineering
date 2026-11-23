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

def test_a_reminder_goes_out_once_and_a_failing_one_is_tried_three_times(conn, doctor, patient, other_patient):
    booked(conn, doctor, patient)
    booked(conn, doctor, other_patient, SLOT + timedelta(minutes=15))
    reminders.plan(conn, now=NOW)
    calls = []

    def gateway(channel, to, body):
        calls.append(to)
        if to == other_patient["phone"]:
            raise ConnectionError("number not reachable")

    start = datetime(2026, 3, 2, 4, 30, tzinfo=UTC)  # Monday 09:30 in Karachi
    for minutes in (0, 15, 40, 100):
        reminders.send_due(conn, gateway, now=start + timedelta(minutes=minutes))
    assert (calls.count(patient["phone"]), calls.count(other_patient["phone"])) == (1, 3)


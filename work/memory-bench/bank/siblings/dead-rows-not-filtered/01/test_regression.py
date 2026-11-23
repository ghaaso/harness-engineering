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

def test_a_cancelled_slot_can_be_booked_again_but_an_occupied_one_cannot(conn, doctor, patient, other_patient):
    cancelled(conn, doctor, patient, SLOT)
    waiting = checked_in(conn, doctor, patient, SLOT + timedelta(minutes=15))
    assert appointments.book(conn, other_patient["id"], doctor["id"], SLOT, now=NOW)["starts_at"] == SLOT
    with pytest.raises(Conflict):
        appointments.book(conn, other_patient["id"], doctor["id"], waiting["starts_at"], now=SLOT - timedelta(minutes=30))


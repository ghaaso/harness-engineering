from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, staff
from clinic_lite.errors import Unauthorized
from conftest import MANAGER_PIN, NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def booked(conn, doctor, patient):
    return appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)


def draft(conn, patient):
    opened = billing.open_invoice(conn, patient["id"], now=NOW)
    return billing.add_line(conn, opened["id"], description="Dressing", unit_paise=150_000, taxable=False)

def test_a_finished_visit_shows_when_it_ended(conn, doctor, patient):
    visit = booked(conn, doctor, patient)
    appointments.check_in(conn, visit["id"], now=SLOT - timedelta(minutes=7))
    ended = SLOT + timedelta(minutes=12)
    done = appointments.complete(conn, visit["id"], now=ended)
    assert (done["status"], done["completed_at"]) == ("completed", ended)


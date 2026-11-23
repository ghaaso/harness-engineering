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

def test_a_moved_visit_shows_its_new_time(conn, doctor, patient):
    visit = booked(conn, doctor, patient)
    new = SLOT + timedelta(hours=2)
    moved = appointments.reschedule(conn, visit["id"], new, now=NOW)
    assert (moved["starts_at"], moved["ends_at"], moved["reschedule_count"]) == (new, new + timedelta(minutes=15), 1)


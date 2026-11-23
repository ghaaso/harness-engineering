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

def test_a_void_invoice_shows_when_and_why(conn, patient):
    pending = draft(conn, patient)
    gone = billing.void(conn, pending["id"], reason="opened by mistake", now=NOW)
    assert (gone["status"], gone["voided_at"], gone["void_reason"]) == ("void", NOW, "opened by mistake")


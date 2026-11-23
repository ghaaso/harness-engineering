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

def test_a_reset_pin_comes_back_unlocked(conn, manager, monkeypatch):
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "2")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    for _ in range(2):
        with pytest.raises(Unauthorized):
            staff.verify(conn, desk["id"], "5555", now=NOW)
    member = staff.reset_pin(conn, desk["id"], "2580", manager_id=manager["id"], manager_pin=MANAGER_PIN, now=NOW)
    assert (member["failed_attempts"], member["locked_until"]) == (0, None)
    assert staff.verify(conn, desk["id"], "2580", now=NOW)["id"] == desk["id"]


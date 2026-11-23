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

def test_a_right_pin_returns_the_member_with_a_clean_slate(conn):
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    with pytest.raises(Unauthorized):
        staff.verify(conn, desk["id"], "5555", now=NOW)
    member = staff.verify(conn, desk["id"], "7391", now=NOW)
    assert sorted(member) == sorted(desk)
    assert member == {**desk, "failed_attempts": 0}


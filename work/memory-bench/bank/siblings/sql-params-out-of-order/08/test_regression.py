from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, paise=80_000):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=paise, taxable=False)
    return billing.issue(conn, invoice["id"], now=NOW)

def test_a_new_staff_member_can_sign_in_and_change_their_pin(conn):
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    assert staff.verify(conn, desk["id"], "7391", now=NOW)["id"] == desk["id"]
    staff.change_pin(conn, desk["id"], "7391", "2580", now=NOW)
    assert staff.verify(conn, desk["id"], "2580", now=NOW)["id"] == desk["id"]


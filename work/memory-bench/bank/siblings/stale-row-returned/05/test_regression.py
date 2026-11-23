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

def test_an_issued_invoice_comes_back_numbered(conn, patient):
    issued = billing.issue(conn, draft(conn, patient)["id"], now=NOW)
    assert (issued["status"], issued["number"], str(issued["due_on"])) == ("issued", "INV-2026-00001", "2026-03-16")
    assert [line["amount_paise"] for line in issued["lines"]] == [150_000]


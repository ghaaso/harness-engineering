from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing
from clinic_lite.errors import Conflict
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
LATER = SLOT + timedelta(minutes=30)


def visit(conn, doctor, patient, status):
    booked = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    if status in ("checked_in", "completed"):
        appointments.check_in(conn, booked["id"], now=SLOT - timedelta(minutes=5))
    if status == "completed":
        appointments.complete(conn, booked["id"], now=SLOT + timedelta(minutes=10))
    if status == "cancelled":
        appointments.cancel(conn, booked["id"], reason="travelling", now=NOW)
    if status == "no_show":
        appointments.mark_no_show(conn, booked["id"], now=SLOT + timedelta(minutes=20))
    return appointments.get(conn, booked["id"])


def draft(conn, patient):
    opened = billing.open_invoice(conn, patient["id"], now=NOW)
    return billing.add_line(conn, opened["id"], description="Dressing", unit_paise=150_000, taxable=False)

def test_a_paid_invoice_keeps_its_price(conn, patient):
    issued = billing.issue(conn, draft(conn, patient)["id"], now=NOW)
    billing.record_payment(conn, issued["id"], 150_000, method="cash", now=NOW)
    with pytest.raises(Conflict):
        billing.set_discount(conn, issued["id"], 500, now=NOW)
    assert billing.get(conn, issued["id"])["total_paise"] == 150_000


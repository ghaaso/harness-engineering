from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_a_cancelled_slot_can_be_booked_again(conn, doctor, patient, other_patient):
    first = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.cancel(conn, first["id"], reason="unwell", now=NOW)
    again = appointments.book(conn, other_patient["id"], doctor["id"], SLOT, now=NOW)
    assert again["starts_at"] == SLOT


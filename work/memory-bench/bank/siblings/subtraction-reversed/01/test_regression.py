from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, patients, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_a_cancellation_two_days_ahead_is_not_late(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(days=2), now=NOW)
    assert appointments.cancel(conn, visit["id"], reason="travelling", now=NOW)["late_cancel"] is False


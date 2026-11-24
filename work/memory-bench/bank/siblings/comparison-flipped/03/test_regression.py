from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, reminders, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_reminders_are_planned_for_the_next_days_visits(conn, doctor, patient, other_patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(days=1), now=NOW)
    assert reminders.plan(conn, now=NOW) == 2


from datetime import datetime, timezone

from clinic_lite import appointments, billing, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_planning_reminders_twice_makes_them_once(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert reminders.plan(conn, now=NOW) == 1
    assert reminders.plan(conn, now=NOW) == 0


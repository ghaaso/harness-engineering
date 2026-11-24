from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, reminders, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_a_patients_upcoming_visits_are_listed(conn, doctor, patient):
    first = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    second = appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(days=1), now=NOW)
    upcoming = appointments.upcoming_for_patient(conn, patient["id"], now=NOW)
    assert [a["id"] for a in upcoming] == [first["id"], second["id"]]


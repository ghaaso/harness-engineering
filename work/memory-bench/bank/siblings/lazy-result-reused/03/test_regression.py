from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reports, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, at):
    invoice = billing.open_invoice(conn, patient["id"], now=at)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, invoice["id"], now=at)

def test_a_doctors_day_counts_its_late_cancellations(conn, doctor, patient, other_patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    dropped = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    appointments.cancel(conn, dropped["id"], reason="unwell", now=SLOT - timedelta(hours=2))
    day = reports.doctor_day(conn, doctor["id"], date(2026, 3, 3))
    assert (day["booked"], day["cancelled"], day["late_cancels"]) == (1, 1, 1)


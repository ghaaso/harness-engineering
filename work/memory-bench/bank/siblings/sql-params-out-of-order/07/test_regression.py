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

def test_a_patient_cannot_see_two_doctors_at_once(conn, doctor, patient):
    other = scheduling.create_doctor(conn, "Dr Salman Raza", tz="Asia/Karachi", fee_paise=250_000, slot_minutes=30)
    for weekday in range(5):
        scheduling.set_working_hours(conn, other["id"], weekday, [(time(9), time(13))])
    appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    with pytest.raises(Conflict):
        appointments.book(conn, patient["id"], other["id"], SLOT, now=NOW)


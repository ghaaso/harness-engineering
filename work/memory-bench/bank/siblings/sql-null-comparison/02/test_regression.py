from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_patient_cannot_be_with_two_doctors_at_once(conn, doctor, patient):
    other = scheduling.create_doctor(conn, "Dr Bilal Shah", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, other["id"])
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(Conflict):
        appointments.book(conn, patient["id"], other["id"], SLOT, now=NOW)


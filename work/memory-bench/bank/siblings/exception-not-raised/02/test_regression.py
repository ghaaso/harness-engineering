from datetime import datetime, timezone

import pytest

from clinic_lite import appointments, billing, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_patient_cannot_see_two_doctors_at_once(conn, doctor, patient):
    other = scheduling.create_doctor(conn, "Dr Bilal Shah", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, other["id"])
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(Conflict):
        appointments.book(conn, patient["id"], other["id"], SLOT, now=NOW)


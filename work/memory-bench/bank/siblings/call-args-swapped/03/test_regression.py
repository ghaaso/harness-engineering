from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reports, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)

def test_a_patient_is_never_booked_in_two_places_at_once(conn, doctor, patient):
    other = scheduling.create_doctor(conn, "Dr Bilal Shah", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, other["id"])
    later = appointments.book(conn, patient["id"], other["id"], SLOT + timedelta(minutes=30), now=NOW)
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(Conflict):
        appointments.reschedule(conn, visit["id"], later["starts_at"], now=NOW)
    with pytest.raises(Conflict):
        appointments.book(conn, patient["id"], doctor["id"], later["starts_at"], now=NOW)


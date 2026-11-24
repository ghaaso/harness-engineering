from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, reports, scheduling
from conftest import NOW

UTC = timezone.utc
TUESDAY = date(2026, 3, 3)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_day_off_set_after_a_booking_shows_no_use(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    scheduling.set_working_hours(conn, doctor["id"], 1, [])
    day = reports.doctor_day(conn, doctor["id"], TUESDAY)
    assert (day["slots"], day["booked"], day["utilisation_bps"]) == (0, 1, 0)


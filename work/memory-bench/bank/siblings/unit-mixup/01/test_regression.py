from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_a_slot_45_minutes_away_can_be_booked_but_not_one_10_minutes_away(conn, doctor, patient, other_patient):
    with pytest.raises(ValidationError):
        appointments.book(conn, patient["id"], doctor["id"], SLOT, now=SLOT - timedelta(minutes=10))
    visit = appointments.book(conn, other_patient["id"], doctor["id"], SLOT, now=SLOT - timedelta(minutes=45))
    assert visit["starts_at"] == SLOT


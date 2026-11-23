from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_cancellation_needs_a_reason(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(ValidationError):
        appointments.cancel(conn, visit["id"], reason="   ", now=NOW)
    assert appointments.get(conn, visit["id"])["status"] == "booked"


from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)

def test_a_doctor_who_has_stopped_seeing_patients_offers_no_slots(conn, doctor):
    scheduling.set_active(conn, doctor["id"], False)
    assert scheduling.available_slots(conn, doctor["id"], TUESDAY, now=NOW) == []


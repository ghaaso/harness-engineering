from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_patient_registered_with_blank_contact_fields_has_none(conn):
    hamza = patients.register(conn, "Hamza Ali", phone="  ", email="", now=NOW)
    assert (hamza["phone"], hamza["email"]) == (None, None)


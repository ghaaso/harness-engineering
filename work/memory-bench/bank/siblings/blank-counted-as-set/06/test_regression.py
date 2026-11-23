from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_blank_email_clears_the_old_one(conn, patient):
    patients.update_contact(conn, patient["id"], email="hamza@example.com")
    assert patients.update_contact(conn, patient["id"], email=" ")["email"] is None


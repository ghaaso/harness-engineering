from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, scheduling, staff
from clinic_lite.errors import NotFound
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
MISSING = 404

def test_a_pin_for_an_unknown_staff_member_is_not_found(conn):
    with pytest.raises(NotFound):
        staff.verify(conn, MISSING, "7391", now=NOW)


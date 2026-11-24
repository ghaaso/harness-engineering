from datetime import date, datetime, timezone

import pytest

from clinic_lite import imports, patients, scheduling

UTC = timezone.utc
JUST_AFTER_MIDNIGHT = datetime(2026, 3, 2, 20, 0, tzinfo=UTC)  # 01:00 on Tuesday 3 March in Karachi

def test_a_baby_born_today_can_be_registered_just_after_midnight(conn):
    baby = patients.register(conn, "Baby of Sana Iqbal", date_of_birth=date(2026, 3, 3), now=JUST_AFTER_MIDNIGHT)
    assert baby["date_of_birth"] == date(2026, 3, 3)


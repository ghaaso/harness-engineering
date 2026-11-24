from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, imports, reminders, staff
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_the_right_pin_lets_a_desk_member_in(conn):
    desk = staff.create(conn, "Imran Qureshi", role="desk", pin="7391")
    assert staff.verify(conn, desk["id"], "7391", now=NOW)["name"] == "Imran Qureshi"


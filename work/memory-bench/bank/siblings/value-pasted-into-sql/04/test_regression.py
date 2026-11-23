from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_staff_member_with_an_apostrophe_in_their_name_is_added(conn):
    nurse = staff.create(conn, "Mary O'Neill", role="desk", pin="7391")
    assert staff.get(conn, nurse["id"])["name"] == "Mary O'Neill"


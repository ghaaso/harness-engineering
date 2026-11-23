from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_doctor_with_an_apostrophe_in_their_name_is_added(conn):
    row = scheduling.create_doctor(conn, "Dr Joseph D'Mello", tz="Asia/Karachi", fee_paise=300_000)
    assert scheduling.get_doctor(conn, row["id"])["name"] == "Dr Joseph D'Mello"


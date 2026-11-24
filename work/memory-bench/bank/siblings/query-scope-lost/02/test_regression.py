from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, scheduling
from conftest import NOW, weekday_hours

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def second_doctor(conn):
    row = scheduling.create_doctor(conn, "Dr Bilal Shah", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, row["id"])
    return row

def test_one_doctors_morning_off_leaves_the_others_free(conn, doctor, patient):
    other = second_doctor(conn)
    scheduling.add_time_off(conn, other["id"], SLOT - timedelta(hours=1), SLOT + timedelta(hours=4), reason="conference")
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert visit["starts_at"] == SLOT


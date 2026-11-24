from datetime import datetime, timedelta, timezone

from clinic_lite import patients, scheduling

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_time_off_on_a_free_afternoon_moves_no_one(conn, doctor):
    off = scheduling.add_time_off(conn, doctor["id"], SLOT + timedelta(hours=5), SLOT + timedelta(hours=8), reason="training")
    assert scheduling.clashes_with_time_off(conn, off["id"]) == []


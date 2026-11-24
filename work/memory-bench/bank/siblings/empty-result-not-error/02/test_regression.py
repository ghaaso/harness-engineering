from datetime import datetime, timedelta, timezone

from clinic_lite import patients, scheduling

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_an_unknown_number_finds_no_one(conn, patient):
    assert patients.find_by_phone(conn, "0333-0000000") == []
    assert [p["full_name"] for p in patients.find_by_phone(conn, "0300 123 4567")] == ["Hamza Ali"]


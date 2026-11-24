from datetime import datetime, timedelta, timezone

from clinic_lite import patients, scheduling

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_searching_for_an_unknown_record_number_finds_no_one(conn, patient):
    assert patients.search(conn, "MRN-000999") == []
    assert [p["full_name"] for p in patients.search(conn, "mrn-000001")] == ["Hamza Ali"]


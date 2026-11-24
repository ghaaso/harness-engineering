from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, reports, scheduling
from conftest import NOW

UTC = timezone.utc
TUESDAY = date(2026, 3, 3)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_doctor_with_no_visits_has_a_no_show_rate_of_zero(conn, doctor):
    scheduling.create_doctor(conn, "Dr Imran Malik", tz="Asia/Karachi", fee_paise=150_000)
    rows = reports.no_show_rates(conn, TUESDAY, TUESDAY)
    assert [(row["name"], row["no_show_bps"]) for row in rows] == [("Dr Ayesha Khan", 0), ("Dr Imran Malik", 0)]


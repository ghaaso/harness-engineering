from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, reports, scheduling
from conftest import NOW

UTC = timezone.utc
TUESDAY = date(2026, 3, 3)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_takings_export_has_a_row_for_every_day(conn):
    text = reports.takings_csv(conn, date(2026, 3, 1), date(2026, 3, 3))
    assert [line.split(",")[0] for line in text.splitlines()] == ["day", "2026-03-01", "2026-03-02", "2026-03-03"]


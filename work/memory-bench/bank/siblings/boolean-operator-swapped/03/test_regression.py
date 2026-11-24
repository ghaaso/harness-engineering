from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, patients, reminders, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_quiet_hours_run_through_midnight():
    assert reminders.in_quiet_hours(datetime(2026, 3, 2, 18, 0, tzinfo=UTC), KARACHI, 21, 8)  # 23:00
    assert reminders.in_quiet_hours(datetime(2026, 3, 2, 21, 0, tzinfo=UTC), KARACHI, 21, 8)  # 02:00
    assert not reminders.in_quiet_hours(datetime(2026, 3, 2, 7, 0, tzinfo=UTC), KARACHI, 21, 8)  # 12:00


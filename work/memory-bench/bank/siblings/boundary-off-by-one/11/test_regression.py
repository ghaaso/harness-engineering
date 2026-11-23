from datetime import date, datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
SECOND = timedelta(seconds=1)


def booked(conn, doctor, patient, at=SLOT):
    return appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)

def test_a_payment_on_the_stroke_of_midnight_counts_on_the_new_day(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=500_000, taxable=False)
    bill = billing.issue(conn, draft["id"], now=NOW)
    midnight = datetime(2026, 3, 3, 19, 0, tzinfo=UTC)  # 00:00 Wednesday in Karachi
    billing.record_payment(conn, bill["id"], 120_000, method="cash", now=midnight)
    by_day = [reports.daily_takings(conn, date(2026, 3, day))["payments_paise"] for day in (3, 4)]
    assert by_day == [0, 120_000]


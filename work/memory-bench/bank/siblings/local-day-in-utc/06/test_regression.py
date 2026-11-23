import time as host
from datetime import date, datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


@pytest.fixture(autouse=True)
def host_clock_in_utc(monkeypatch):
    monkeypatch.setenv("TZ", "UTC")  # as on the servers
    host.tzset()
    yield
    monkeypatch.undo()
    host.tzset()


def doctor_in(conn, tz, start, end, name="Dr Kenji Sato"):
    doc = scheduling.create_doctor(conn, name, tz=tz, fee_paise=200_000)
    for weekday in range(5):
        scheduling.set_working_hours(conn, doc["id"], weekday, [(start, end)])
    return doc


def local(day, hour, minute, tz):
    return datetime.combine(day, time(hour, minute), tzinfo=ZoneInfo(tz)).astimezone(UTC)

def test_takings_at_a_dubai_branch_count_the_whole_dubai_day(conn, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_TZ", "Asia/Dubai")
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=500_000, taxable=False)
    bill = billing.issue(conn, draft["id"], now=NOW)
    for hour, minute in ((0, 30), (23, 30)):
        billing.record_payment(conn, bill["id"], 100_000, method="cash", now=local(date(2026, 3, 4), hour, minute, "Asia/Dubai"))
    assert reports.daily_takings(conn, date(2026, 3, 4))["payments_paise"] == 200_000


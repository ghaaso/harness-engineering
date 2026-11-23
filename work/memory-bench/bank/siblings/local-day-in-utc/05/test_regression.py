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

def test_the_first_invoice_after_new_year_in_karachi_starts_the_new_series(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=50_000, taxable=False)
    new_year = datetime(2026, 12, 31, 19, 20, tzinfo=UTC)  # 1 January 2027, 00:20 in Karachi
    issued = billing.issue(conn, draft["id"], now=new_year)
    assert (issued["number"], str(issued["due_on"])) == ("INV-2027-00001", "2027-01-15")


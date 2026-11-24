from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reports, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)

def test_tuesdays_takings_and_schedule_agree(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Consultation", unit_paise=200_000, taxable=False)
    bill = billing.issue(conn, draft["id"], now=NOW)
    billing.record_payment(conn, bill["id"], 200_000, method="cash", now=SLOT)
    assert [a["id"] for a in appointments.day_schedule(conn, doctor["id"], TUESDAY)] == [visit["id"]]
    assert reports.daily_takings(conn, TUESDAY)["payments_paise"] == 200_000


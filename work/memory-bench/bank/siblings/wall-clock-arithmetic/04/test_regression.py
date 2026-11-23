from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked
from conftest import NOW

UTC = timezone.utc


def utc(*args):
    return datetime(*args, tzinfo=UTC)


def london_doctor(conn, weekday, start, end):
    row = scheduling.create_doctor(conn, "Dr Emma Hale", tz="Europe/London", fee_paise=500_000)
    scheduling.set_working_hours(conn, row["id"], weekday, [(start, end)])
    return row

def test_a_london_clinics_takings_keep_to_its_own_day(conn, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_TZ", "Europe/London")
    late = utc(2026, 3, 29, 23, 30)  # Monday 00:30 BST
    invoice = billing.open_invoice(conn, patient["id"], now=late)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    billing.issue(conn, invoice["id"], now=late)
    billing.record_payment(conn, invoice["id"], 80_000, method="cash", now=late)
    sunday, monday = reports.daily_takings(conn, date(2026, 3, 29)), reports.daily_takings(conn, date(2026, 3, 30))
    assert (sunday["payments_paise"], monday["payments_paise"]) == (0, 80_000)


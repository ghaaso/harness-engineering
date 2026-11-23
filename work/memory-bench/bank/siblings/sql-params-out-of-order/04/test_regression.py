from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, paise=80_000):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=paise, taxable=False)
    return billing.issue(conn, invoice["id"], now=NOW)

def test_a_new_doctor_keeps_their_fee_and_slot_length(conn):
    row = scheduling.create_doctor(conn, "Dr Imran Qureshi", tz="Asia/Karachi", fee_paise=350_000, slot_minutes=20)
    assert (row["fee_paise"], row["slot_minutes"]) == (350_000, 20)


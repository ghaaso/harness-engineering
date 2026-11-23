from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reports, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, at):
    invoice = billing.open_invoice(conn, patient["id"], now=at)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, invoice["id"], now=at)

def test_a_doctors_day_offers_all_its_slots(conn, doctor):
    assert len(scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=NOW)) == 16
    assert reports.doctor_day(conn, doctor["id"], date(2026, 3, 3))["slots"] == 16


from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports
from conftest import NOW

UTC = timezone.utc
MONDAY = date(2026, 3, 2)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_days_takings_count_every_payment(conn, patient):
    bill = invoice(conn, patient, 500_000)
    billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)
    billing.record_payment(conn, bill["id"], 300_000, method="card", reference="AUTH 7", now=NOW)
    takings = reports.daily_takings(conn, MONDAY)
    assert (takings["payments_paise"], takings["by_method"]["cash"], takings["by_method"]["card"]) == (400_000, 100_000, 300_000)


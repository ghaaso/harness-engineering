from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reminders, reports
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_each_days_takings_stand_alone(conn, patient):
    bill = invoice(conn, patient, 500_000)
    billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)
    billing.record_payment(conn, bill["id"], 200_000, method="card", reference="AUTH 9", now=NOW + timedelta(days=1))
    assert reports.daily_takings(conn, date(2026, 3, 2))["by_method"] == {"cash": 100_000, "card": 0, "bank": 0}
    assert reports.daily_takings(conn, date(2026, 3, 3))["by_method"] == {"cash": 0, "card": 200_000, "bank": 0}


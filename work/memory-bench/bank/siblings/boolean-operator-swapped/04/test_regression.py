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

def test_cash_needs_no_reference_but_card_and_bank_do(conn, patient):
    bill = invoice(conn, patient, 300_000)
    for method in ("card", "bank"):
        with pytest.raises(ValidationError):
            billing.record_payment(conn, bill["id"], 100_000, method=method, now=NOW)
    assert billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)["amount_paise"] == 100_000


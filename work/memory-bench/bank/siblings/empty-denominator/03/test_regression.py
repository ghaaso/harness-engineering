from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, reports, scheduling
from conftest import NOW

UTC = timezone.utc
TUESDAY = date(2026, 3, 3)
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_bill_of_free_items_comes_to_nothing(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    bill = billing.add_line(conn, draft["id"], description="Follow-up visit, no charge", unit_paise=0, taxable=False)
    assert bill["total_paise"] == 0
    assert billing.issue(conn, draft["id"], now=NOW)["status"] == "paid"


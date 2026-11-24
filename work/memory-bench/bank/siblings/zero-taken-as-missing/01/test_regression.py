from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing
from clinic_lite.config import get_settings
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_free_line_can_go_on_a_bill(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Consultation", unit_paise=200_000, taxable=False)
    bill = billing.add_line(conn, draft["id"], description="Follow-up visit, no charge", unit_paise=0, taxable=False)
    assert [(line["description"], line["amount_paise"]) for line in bill["lines"]] == [
        ("Consultation", 200_000), ("Follow-up visit, no charge", 0)]


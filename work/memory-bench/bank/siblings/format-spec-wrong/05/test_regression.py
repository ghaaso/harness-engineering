from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import billing, imports, money, reminders, staff
from clinic_lite.errors import Conflict, Locked, Unauthorized
from conftest import NOW

UTC = timezone.utc

def test_the_first_invoice_of_the_year_is_numbered_00001(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=50_000, taxable=False)
    assert billing.issue(conn, draft["id"], now=NOW)["number"] == "INV-2026-00001"


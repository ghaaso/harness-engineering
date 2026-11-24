from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing
from clinic_lite.errors import Conflict
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_only_an_unpaid_invoice_can_be_void(conn, patient):
    unpaid = issued(conn, patient, 200_000)
    assert billing.void(conn, unpaid["id"], reason="entered twice", now=NOW)["status"] == "void"
    part_paid = issued(conn, patient, 300_000)
    billing.record_payment(conn, part_paid["id"], 100_000, method="cash", now=NOW)
    with pytest.raises(Conflict):
        billing.void(conn, part_paid["id"], reason="entered twice", now=NOW)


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

def test_no_more_than_a_payment_can_be_given_back(conn, patient):
    bill = issued(conn, patient, 300_000)
    first = billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)
    billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)
    billing.refund(conn, first["id"], 60_000, reason="charged for a dressing not used", now=NOW)
    with pytest.raises(Conflict):
        billing.refund(conn, first["id"], 60_000, reason="charged for a dressing not used", now=NOW)


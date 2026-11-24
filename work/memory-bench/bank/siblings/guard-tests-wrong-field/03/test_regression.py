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


def count(conn, table):
    return conn.execute(f"SELECT count(*) AS n FROM {table}").fetchone()["n"]

def test_an_invoice_paid_in_two_parts_is_paid(conn, patient):
    bill = issued(conn, patient, 300_000)
    billing.record_payment(conn, bill["id"], 100_000, method="cash", now=NOW)
    billing.record_payment(conn, bill["id"], 200_000, method="cash", now=NOW)
    assert (billing.get(conn, bill["id"])["status"], count(conn, "payments")) == ("paid", 2)


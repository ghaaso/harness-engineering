from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Conflict
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, paise=80_000):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=paise, taxable=False)
    return billing.issue(conn, invoice["id"], now=NOW)

def test_a_retried_card_payment_is_taken_once(conn, patient):
    invoice = issued_invoice(conn, patient)
    first = billing.record_payment(conn, invoice["id"], 30_000, method="card", reference="4417", key="desk1-0001", now=NOW)
    again = billing.record_payment(conn, invoice["id"], 30_000, method="card", reference="4417", key="desk1-0001", now=NOW)
    assert (again["id"], again["note"]) == (first["id"], "4417")
    assert billing.get(conn, invoice["id"])["paid_paise"] == 30_000


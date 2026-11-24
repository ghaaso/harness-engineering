from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_patient_who_owes_nothing_has_a_balance_of_zero(conn, patient, other_patient):
    invoice(conn, other_patient, 250_000)
    assert billing.patient_balance(conn, patient["id"]) == 0
    assert billing.patient_balance(conn, other_patient["id"]) == 250_000


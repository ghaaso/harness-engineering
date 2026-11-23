from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_card_payment_with_a_blank_reference_is_refused(conn, patient):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    billing.issue(conn, invoice["id"], now=NOW)
    with pytest.raises(ValidationError):
        billing.record_payment(conn, invoice["id"], 80_000, method="card", reference="  ", now=NOW)
    assert billing.record_payment(conn, invoice["id"], 80_000, method="cash", reference="", now=NOW)["note"] is None


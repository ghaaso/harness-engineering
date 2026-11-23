from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_free_text_line_needs_a_description(conn, patient):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    with pytest.raises(ValidationError):
        billing.add_line(conn, invoice["id"], description="   ", unit_paise=50_000)
    assert billing.get(conn, invoice["id"])["lines"] == []


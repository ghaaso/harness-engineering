from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_an_invoice_opens_when_settings_are_left_blank(conn, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_TAX_BPS", "")
    monkeypatch.setenv("CLINIC_TZ", " ")
    assert billing.open_invoice(conn, patient["id"], now=NOW)["tax_bps"] == 1500


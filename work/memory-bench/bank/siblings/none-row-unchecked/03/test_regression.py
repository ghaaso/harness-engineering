from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, scheduling, staff
from clinic_lite.errors import NotFound
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
MISSING = 404

def test_an_unknown_service_code_is_not_found(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    with pytest.raises(NotFound):
        billing.add_line(conn, draft["id"], service_code="XRAY-CHEST")
    assert billing.get(conn, draft["id"])["lines"] == []


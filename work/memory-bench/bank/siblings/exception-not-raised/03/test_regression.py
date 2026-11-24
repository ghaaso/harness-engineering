from datetime import datetime, timezone

import pytest

from clinic_lite import appointments, billing, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_void_invoice_cannot_be_voided_again(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.void(conn, draft["id"], reason="opened by mistake", now=NOW)
    with pytest.raises(Conflict):
        billing.void(conn, draft["id"], reason="opened by mistake", now=NOW)


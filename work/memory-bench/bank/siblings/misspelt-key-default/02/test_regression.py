from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)

def test_only_a_late_cancellation_is_billed(conn, doctor, patient, other_patient):
    late = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    early = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(days=3), now=NOW)
    appointments.cancel(conn, late["id"], reason="unwell", now=SLOT - timedelta(hours=2))
    appointments.cancel(conn, early["id"], reason="travelling", now=SLOT - timedelta(hours=2))
    bill = billing.bill_appointment(conn, late["id"], now=SLOT)
    assert [(line["description"], line["amount_paise"]) for line in bill["lines"]] == [("Late cancellation fee", 100_000)]
    with pytest.raises(Conflict):
        billing.bill_appointment(conn, early["id"], now=SLOT)


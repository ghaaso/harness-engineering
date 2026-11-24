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

def test_a_visit_moves_twice_and_then_no_more(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.reschedule(conn, visit["id"], SLOT + timedelta(minutes=30), now=NOW)
    appointments.reschedule(conn, visit["id"], SLOT + timedelta(minutes=60), now=NOW)
    with pytest.raises(Conflict):
        appointments.reschedule(conn, visit["id"], SLOT + timedelta(minutes=90), now=NOW)


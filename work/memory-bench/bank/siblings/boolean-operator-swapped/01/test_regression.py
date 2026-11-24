from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, patients, reminders, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_doctor_who_has_stopped_seeing_patients_offers_no_slots(conn, doctor):
    scheduling.set_active(conn, doctor["id"], False)
    assert scheduling.available_slots(conn, doctor["id"], TUESDAY, now=NOW) == []
    scheduling.set_active(conn, doctor["id"], True)
    assert scheduling.available_slots(conn, doctor["id"], TUESDAY, now=NOW)[:1] == [SLOT]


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

@pytest.mark.parametrize("phone", ["0300-12", "0300-12x4567"])
def test_a_phone_number_that_is_not_one_is_refused(conn, phone):
    with pytest.raises(ValidationError):
        patients.register(conn, "Hamza Ali", phone=phone, now=NOW)


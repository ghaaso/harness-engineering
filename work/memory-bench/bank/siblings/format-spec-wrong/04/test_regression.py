from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import billing, imports, money, reminders, staff
from clinic_lite.errors import Conflict, Locked, Unauthorized
from conftest import NOW

UTC = timezone.utc

@pytest.mark.parametrize("paise, text", [(123_405, "1234.05"), (-150, "-1.50"), (100_000, "1000.00")])
def test_spreadsheet_amounts_keep_their_value(paise, text):
    assert money.plain_rupees(paise) == text


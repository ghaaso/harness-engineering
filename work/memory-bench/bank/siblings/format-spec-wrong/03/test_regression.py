from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import billing, imports, money, reminders, staff
from clinic_lite.errors import Conflict, Locked, Unauthorized
from conftest import NOW

UTC = timezone.utc

@pytest.mark.parametrize("paise, text", [(1205, "Rs 12.05"), (-5, "-Rs 0.05"), (12_345_600, "Rs 123,456.00")])
def test_amounts_print_as_on_a_bill(paise, text):
    assert money.format_paise(paise) == text


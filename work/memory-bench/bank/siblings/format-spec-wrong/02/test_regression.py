from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import billing, imports, money, reminders, staff
from clinic_lite.errors import Conflict, Locked, Unauthorized
from conftest import NOW

UTC = timezone.utc

def test_a_locked_account_says_when_to_try_again(conn, manager):
    two_pm = datetime(2026, 3, 2, 9, 0, tzinfo=UTC)  # 14:00 in Karachi
    for _ in range(4):
        with pytest.raises(Unauthorized):
            staff.verify(conn, manager["id"], "1357", now=two_pm)
    with pytest.raises(Locked, match="after 14:15"):
        staff.verify(conn, manager["id"], "1357", now=two_pm)


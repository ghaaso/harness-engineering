from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_refund_mirrors_its_charge_to_the_paisa():
    assert [money.apply_bps(1_110, 1500), money.apply_bps(-1_110, 1500)] == [167, -167]


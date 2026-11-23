from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_price_typed_with_paise_is_read_exactly():
    assert [money.parse_rupees(text) for text in ("Rs 1,150.10", "0.29", "PKR 12.5")] == [115_010, 29, 1_250]


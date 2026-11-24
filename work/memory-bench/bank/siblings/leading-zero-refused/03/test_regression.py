from datetime import date

from clinic_lite import imports, money
from clinic_lite.config import get_settings

def test_a_date_with_leading_zeros_is_read_day_first():
    assert imports.parse_date("03/04/1990") == date(1990, 4, 3)


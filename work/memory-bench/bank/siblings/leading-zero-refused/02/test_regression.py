from datetime import date

from clinic_lite import imports, money
from clinic_lite.config import get_settings

def test_twelve_rupees_five_paise_is_read_as_1205():
    assert money.parse_rupees("Rs 12.05") == 1_205


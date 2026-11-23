from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

@pytest.mark.parametrize("text", ["Rs 12.345", "1500/-", "100 50"])
def test_amounts_that_are_not_plain_rupees_are_refused(text):
    with pytest.raises(ValidationError):
        money.parse_rupees(text)
    assert money.parse_rupees("Rs 1,500.50") == 150_050


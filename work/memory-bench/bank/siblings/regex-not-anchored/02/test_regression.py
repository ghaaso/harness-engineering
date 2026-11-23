from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

@pytest.mark.parametrize("text", ["1,500,00", "Rs 12,345,6"])
def test_amounts_with_misplaced_commas_are_refused(text):
    with pytest.raises(ValidationError):
        money.parse_rupees(text)
    assert money.parse_rupees("Rs 1,23,456.50") == 12_345_650


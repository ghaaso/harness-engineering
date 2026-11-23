from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

@pytest.mark.parametrize("pin", ["482619375", "4826x", "4826\n"])
def test_a_pin_that_is_not_4_to_8_digits_is_refused(conn, pin):
    with pytest.raises(ValidationError):
        staff.create(conn, "Bilal Ahmed", role="desk", pin=pin)


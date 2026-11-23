from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

@pytest.mark.parametrize("text", ["03/04/19901", "12/05/1985 10:30"])
def test_garbled_dates_are_refused(text):
    with pytest.raises(ValidationError):
        imports.parse_date(text)
    assert imports.parse_date("03/04/1990") == date(1990, 4, 3)


from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

@pytest.mark.parametrize("code", ["9200", "92-"])
def test_a_country_code_of_the_wrong_shape_fails_loudly(monkeypatch, code):
    monkeypatch.setenv("CLINIC_DEFAULT_COUNTRY_CODE", code)
    with pytest.raises(ConfigError, match="CLINIC_DEFAULT_COUNTRY_CODE"):
        get_settings()


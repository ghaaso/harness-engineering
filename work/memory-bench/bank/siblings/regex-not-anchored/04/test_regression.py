from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

@pytest.mark.parametrize("code", ["xray chest", "ULTRASOUND-ABDOMEN-FULL"])
def test_bad_service_codes_are_refused(conn, code):
    with pytest.raises(ValidationError):
        billing.create_service(conn, code, "Imaging", price_paise=150_000)
    assert billing.create_service(conn, " xray-chest ", "Imaging", price_paise=150_000)["code"] == "XRAY-CHEST"


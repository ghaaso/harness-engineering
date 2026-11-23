from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_an_email_field_holding_two_addresses_is_refused(conn):
    with pytest.raises(ValidationError):
        patients.register(conn, "Hamza Ali", email="hamza@example.com sana@example.com", now=NOW)
    assert patients.register(conn, "Hamza Ali", email=" Hamza@Example.com ", now=NOW)["email"] == "hamza@example.com"


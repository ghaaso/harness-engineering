import pytest

from clinic_lite import imports, scheduling
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_a_doctors_zone_typed_with_a_double_slash_is_refused(conn):
    with pytest.raises(ValidationError):
        scheduling.create_doctor(conn, "Dr Ayesha Khan", tz="Asia//Karachi", fee_paise=200_000)


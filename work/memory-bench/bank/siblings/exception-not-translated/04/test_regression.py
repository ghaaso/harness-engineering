import pytest

from clinic_lite import imports, scheduling
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_an_impossible_birth_date_is_refused_as_a_date(conn):
    with pytest.raises(ValidationError):
        imports.parse_date("31/02/1990")
    report = imports.import_patients(conn, "name,date_of_birth\nAli Raza,31/02/1990\n", filename="old.csv", now=NOW)
    assert [error["line"] for error in report["errors"]] == [2]


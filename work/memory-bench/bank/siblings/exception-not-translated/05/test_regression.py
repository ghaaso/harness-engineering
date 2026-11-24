import pytest

from clinic_lite import imports, scheduling
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_a_file_with_a_runaway_quote_is_refused_with_its_line(conn):
    text = "name,phone\nHamza Ali,0300-1234567\n\"" + "x" * 140_000 + "\n"
    with pytest.raises(ValidationError, match="line"):
        imports.import_patients(conn, text, filename="broken.csv", now=NOW)


import pytest

from clinic_lite import imports, patients, staff
from clinic_lite.errors import ValidationError

@pytest.mark.parametrize("text", ["03x04x1990", "03 04 1990"])
def test_a_date_with_odd_separators_is_refused(text):
    with pytest.raises(ValidationError):
        imports.parse_date(text)


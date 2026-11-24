import pytest

from clinic_lite import imports, money, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

@pytest.mark.parametrize("text, paise", [("Rs 1,500", 150_000), ("1,23,456.50", 12_345_650)])
def test_amounts_with_thousands_separators_are_read(text, paise):
    assert money.parse_rupees(text) == paise


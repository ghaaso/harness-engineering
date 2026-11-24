import pytest

from clinic_lite import money

@pytest.mark.parametrize("paise, text", [(-123_450, "-1234.50"), (-5, "-0.05"), (123_450, "1234.50")])
def test_refunds_in_a_spreadsheet_keep_their_value(paise, text):
    assert money.plain_rupees(paise) == text


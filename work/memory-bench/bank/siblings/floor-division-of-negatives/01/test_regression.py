import pytest

from clinic_lite import money

@pytest.mark.parametrize("paise, text", [(-5, "-Rs 0.05"), (-150_050, "-Rs 1,500.50"), (150_050, "Rs 1,500.50")])
def test_credits_print_like_charges_with_a_minus(paise, text):
    assert money.format_paise(paise) == text


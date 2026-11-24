import pytest

from clinic_lite import money

def test_a_refund_splits_like_the_charge_it_reverses():
    assert money.allocate(100, [1, 1, 1]) == [34, 33, 33]
    assert money.allocate(-100, [1, 1, 1]) == [-34, -33, -33]


from clinic_lite import billing, money
from conftest import NOW

def test_a_rupee_split_three_ways_adds_up():
    parts = money.allocate(100, [1, 1, 1])
    assert (sum(parts), parts) == (100, [34, 33, 33])


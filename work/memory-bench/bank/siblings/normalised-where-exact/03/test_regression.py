import pytest

from clinic_lite import billing, imports, staff
from clinic_lite.errors import Unauthorized
from conftest import NOW

@pytest.mark.parametrize("typed", ["7391 ", " 7391", "7391\n"])
def test_a_pin_typed_with_extra_characters_is_refused(conn, typed):
    desk = staff.create(conn, "Imran Qureshi", role="desk", pin="7391")
    with pytest.raises(Unauthorized):
        staff.verify(conn, desk["id"], typed, now=NOW)


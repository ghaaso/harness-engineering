import pytest

from clinic_lite import imports, patients, staff
from clinic_lite.errors import ValidationError

@pytest.mark.parametrize("pin", ["٤٨٢٦", "４８２６"])
def test_these_pins_are_refused(pin):
    with pytest.raises(ValidationError):
        staff.check_pin(pin)


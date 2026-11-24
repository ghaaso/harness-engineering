import pytest

from clinic_lite import imports, money, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

def test_a_doctors_name_is_saved_tidy_and_a_blank_one_refused(conn):
    with pytest.raises(ValidationError):
        scheduling.create_doctor(conn, "   ", tz="Asia/Karachi", fee_paise=200_000)
    doctor = scheduling.create_doctor(conn, "  Dr  Ayesha   Khan ", tz="Asia/Karachi", fee_paise=200_000)
    assert doctor["name"] == "Dr Ayesha Khan"


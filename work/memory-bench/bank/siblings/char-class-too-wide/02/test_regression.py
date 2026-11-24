import pytest

from clinic_lite import imports, patients, staff
from clinic_lite.errors import ValidationError

@pytest.mark.parametrize("email", ["hamza@@example.com", "hamza ali@example.com", "hamza@example@clinic.pk"])
def test_an_email_with_a_stray_at_or_space_is_refused(email):
    with pytest.raises(ValidationError):
        patients.normalize_email(email)


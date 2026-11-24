import pytest

from clinic_lite import imports, scheduling
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_a_setting_that_is_not_a_whole_number_fails_loudly(monkeypatch):
    monkeypatch.setenv("CLINIC_LATE_CANCEL_HOURS", "twenty four")
    with pytest.raises(ConfigError, match="CLINIC_LATE_CANCEL_HOURS"):
        get_settings()


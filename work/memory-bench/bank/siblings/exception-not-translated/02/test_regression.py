import pytest

from clinic_lite import imports, scheduling
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_a_clinic_zone_with_a_stray_slash_fails_loudly(monkeypatch):
    monkeypatch.setenv("CLINIC_TZ", "Asia/Karachi/")
    with pytest.raises(ConfigError, match="CLINIC_TZ"):
        get_settings()


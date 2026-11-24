from datetime import date

from clinic_lite import imports, money
from clinic_lite.config import get_settings

def test_quiet_hours_can_end_at_08(monkeypatch):
    monkeypatch.setenv("CLINIC_QUIET_END_HOUR", "08")
    assert get_settings().quiet_end_hour == 8


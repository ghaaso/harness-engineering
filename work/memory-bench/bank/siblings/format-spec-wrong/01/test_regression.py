from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import billing, imports, money, reminders, staff
from clinic_lite.errors import Conflict, Locked, Unauthorized
from conftest import NOW

UTC = timezone.utc

def test_the_reminder_gives_the_time_of_the_visit():
    row = {"patient_name": "Hamza Ali", "doctor_name": "Dr Ayesha Khan", "starts_at": datetime(2026, 3, 3, 5, 30, tzinfo=UTC)}
    assert reminders.render(row) == "Reminder: Hamza Ali, you see Dr Ayesha Khan on Tue 3 Mar at 10:30."


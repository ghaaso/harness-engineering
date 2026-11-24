from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import billing, imports, money, reminders, staff
from clinic_lite.errors import Conflict, Locked, Unauthorized
from conftest import NOW

UTC = timezone.utc

def test_a_repeat_import_names_the_day_of_the_first(conn):
    text = "name,phone\nHamza Ali,0300-1234567\n"
    imports.import_patients(conn, text, filename="march.csv", now=NOW)
    with pytest.raises(Conflict, match="on 2026-03-02"):
        imports.import_patients(conn, text, filename="march-again.csv", now=NOW + timedelta(days=3))


from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_connect_opens_the_database_named_in_the_environment(db_url, monkeypatch):
    for url in (db_url, make_conninfo(db_url, dbname="postgres")):
        monkeypatch.setenv("CLINIC_DATABASE_URL", url)
        with db.connect() as opened:
            name = opened.execute("SELECT current_database() AS name").fetchone()["name"]
        assert name == conninfo_to_dict(url)["dbname"]


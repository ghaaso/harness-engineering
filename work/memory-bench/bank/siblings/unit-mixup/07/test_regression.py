from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_imported_prices_keep_their_rupees_and_paise(conn):
    text = "code,name,price\nCBC,Blood count,\"Rs 1,200\"\nECG,Heart tracing,Rs 450.50\n"
    imports.import_services(conn, text, filename="prices.csv", now=NOW)
    prices = conn.execute("SELECT code, price_paise FROM services ORDER BY code").fetchall()
    assert [(p["code"], p["price_paise"]) for p in prices] == [("CBC", 120_000), ("ECG", 45_050)]


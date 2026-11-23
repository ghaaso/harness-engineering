from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_each_invoice_takes_the_tax_rate_set_when_it_opens(conn, patient, monkeypatch):
    rates = []
    for bps in ("1700", "1300"):
        monkeypatch.setenv("CLINIC_TAX_BPS", bps)
        rates.append(billing.open_invoice(conn, patient["id"], now=NOW)["tax_bps"])
    assert rates == [1700, 1300]


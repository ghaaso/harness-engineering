from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_each_invoice_is_due_by_the_setting_when_it_is_issued(conn, patient, monkeypatch):
    due = []
    for days in ("7", "30"):
        monkeypatch.setenv("CLINIC_INVOICE_DUE_DAYS", days)
        invoice = billing.open_invoice(conn, patient["id"], now=NOW)
        billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
        due.append(billing.issue(conn, invoice["id"], now=NOW)["due_on"])
    assert due == [date(2026, 3, 9), date(2026, 4, 1)]


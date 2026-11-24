from datetime import date, datetime, timezone

from clinic_lite import appointments, billing, scheduling
from conftest import NOW, weekday_hours


def utc(*parts):
    return datetime(*parts, tzinfo=timezone.utc)


def twenty_minute_doctor(conn):
    row = scheduling.create_doctor(conn, "Dr Hina Baig", tz="Asia/Karachi", fee_paise=250_000, slot_minutes=20)
    weekday_hours(conn, row["id"])
    return row

def test_an_open_draft_keeps_the_tax_rate_it_was_opened_with(conn, patient, monkeypatch):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    monkeypatch.setenv("CLINIC_TAX_BPS", "1000")
    bill = billing.add_line(conn, draft["id"], description="Dressing", unit_paise=100_000)
    assert (bill["tax_bps"], bill["tax_paise"], bill["total_paise"]) == (1_500, 15_000, 115_000)


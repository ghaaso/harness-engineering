from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_draft_is_taxed_at_the_rate_of_the_day_it_was_opened(conn, patient, monkeypatch):
    before = billing.open_invoice(conn, patient["id"], now=NOW)
    monkeypatch.setenv("CLINIC_TAX_BPS", "1000")
    after = billing.open_invoice(conn, patient["id"], now=NOW)
    old = billing.add_line(conn, before["id"], description="Dressing", unit_paise=100_000)
    new = billing.add_line(conn, after["id"], description="Dressing", unit_paise=100_000)
    assert (old["tax_paise"], new["tax_paise"]) == (15_000, 10_000)


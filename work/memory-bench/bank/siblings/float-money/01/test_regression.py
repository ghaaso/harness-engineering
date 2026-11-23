from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_tax_on_a_cheap_taxable_item(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    invoice = billing.add_line(conn, draft["id"], description="Syringe", unit_paise=1_110, taxable=True)
    assert (invoice["tax_paise"], invoice["total_paise"]) == (167, 1_277)


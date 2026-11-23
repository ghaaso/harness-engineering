from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_five_percent_discount_on_three_dressing_packs(conn, patient):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Dressing pack", unit_paise=1_110, quantity=3, taxable=False)
    invoice = billing.set_discount(conn, draft["id"], 500, now=NOW)
    assert (invoice["discount_paise"], invoice["total_paise"]) == (167, 3_163)


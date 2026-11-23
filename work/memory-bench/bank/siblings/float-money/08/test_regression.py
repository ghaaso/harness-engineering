from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_price_list_keeps_its_prices_to_the_paisa(conn):
    text = 'code,name,price\nINJ-B12,Vitamin B12 injection,"Rs 1,150.10"\nCOT-1,Cotton roll,Rs 0.57\n'
    report = imports.import_services(conn, text, filename="prices.csv", now=NOW)
    assert report["errors"] == []
    assert [billing.get_service(conn, code)["price_paise"] for code in ("INJ-B12", "COT-1")] == [115_010, 57]


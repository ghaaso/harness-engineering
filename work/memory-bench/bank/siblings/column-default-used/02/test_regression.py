from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_visits_bill_takes_the_current_tax_rate(conn, doctor, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_TAX_BPS", "1000")
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.check_in(conn, visit["id"], now=SLOT - timedelta(minutes=5))
    appointments.complete(conn, visit["id"], now=SLOT + timedelta(minutes=10))
    bill = billing.bill_appointment(conn, visit["id"], now=SLOT + timedelta(minutes=15))
    bill = billing.add_line(conn, bill["id"], description="Dressing", unit_paise=100_000)
    assert (bill["tax_bps"], bill["tax_paise"]) == (1_000, 10_000)


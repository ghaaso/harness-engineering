from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_late_cancellation_is_charged_half_the_fee(conn, patient):
    doc = scheduling.create_doctor(conn, "Dr Saima Raza", tz="Asia/Karachi", fee_paise=150_005)
    weekday_hours(conn, doc["id"])
    visit = appointments.book(conn, patient["id"], doc["id"], SLOT, now=NOW)
    appointments.cancel(conn, visit["id"], reason="unwell", now=SLOT - timedelta(hours=3))
    assert billing.bill_appointment(conn, visit["id"], now=SLOT)["total_paise"] == 75_003


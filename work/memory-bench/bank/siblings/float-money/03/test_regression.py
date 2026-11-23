from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, money, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_missed_visit_is_charged_a_quarter_of_the_fee(conn, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_LATE_CANCEL_FEE_BPS", "2500")
    doc = scheduling.create_doctor(conn, "Dr Saima Raza", tz="Asia/Karachi", fee_paise=150_010)
    weekday_hours(conn, doc["id"])
    visit = appointments.book(conn, patient["id"], doc["id"], SLOT, now=NOW)
    appointments.mark_no_show(conn, visit["id"], now=SLOT + timedelta(minutes=20))
    assert billing.bill_appointment(conn, visit["id"], now=SLOT + timedelta(hours=1))["total_paise"] == 37_503


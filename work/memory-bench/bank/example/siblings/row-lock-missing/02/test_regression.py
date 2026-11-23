from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, scheduling, staff
from clinic_lite.errors import Conflict, Locked
from conftest import NOW, blocked_on_lock, in_thread, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
AFTER = SLOT + timedelta(minutes=30)

def test_one_patient_booked_with_two_doctors_at_once_gets_only_one(conn, connect, doctor, patient):
    other = scheduling.create_doctor(conn, "Dr Imran Malik", tz="Asia/Karachi", fee_paise=150_000)
    weekday_hours(conn, other["id"])
    first, second = connect(), connect()
    with first.transaction():
        appointments.book(first, patient["id"], doctor["id"], SLOT, now=NOW)
        thread, result = in_thread(lambda: appointments.book(second, patient["id"], other["id"], SLOT, now=NOW))
        assert blocked_on_lock(conn, second, thread), f"the second booking did not wait: {result}"
    thread.join(5)
    assert isinstance(result.get("error"), Conflict)


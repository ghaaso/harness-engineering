from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, scheduling, staff
from clinic_lite.errors import Conflict, Locked
from conftest import NOW, blocked_on_lock, in_thread, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
AFTER = SLOT + timedelta(minutes=30)

def test_two_desks_taking_the_whole_balance_at_once_take_it_once(conn, connect, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.check_in(conn, visit["id"], now=SLOT - timedelta(minutes=5))
    appointments.complete(conn, visit["id"], now=SLOT + timedelta(minutes=10))
    draft = billing.bill_appointment(conn, visit["id"], now=SLOT + timedelta(minutes=11))
    invoice = billing.issue(conn, draft["id"], now=AFTER)
    fee = 200_000  # the doctor fixture's Rs 2,000
    first, second = connect(), connect()
    with first.transaction():
        billing.record_payment(first, invoice["id"], fee, method="cash", now=AFTER)
        thread, result = in_thread(lambda: billing.record_payment(second, invoice["id"], fee, method="cash", now=AFTER))
        assert blocked_on_lock(conn, second, thread), f"the second payment did not wait: {result}"
    thread.join(5)
    assert isinstance(result.get("error"), Conflict)


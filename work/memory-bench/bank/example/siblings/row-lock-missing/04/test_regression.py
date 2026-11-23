from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, scheduling, staff
from clinic_lite.errors import Conflict, Locked
from conftest import NOW, blocked_on_lock, in_thread, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
AFTER = SLOT + timedelta(minutes=30)

def test_two_desks_typing_wrong_pins_at_once_both_count(conn, connect, monkeypatch):
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "2")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    first, second = connect(), connect()
    with first.transaction():
        # The first desk's wrong PIN, counted but not yet committed.
        first.execute("UPDATE staff SET failed_attempts = 1 WHERE id = %s", (desk["id"],))
        thread, result = in_thread(lambda: staff.verify(second, desk["id"], "5555", now=NOW))
        assert blocked_on_lock(conn, second, thread), f"the second check did not wait: {result}"
    thread.join(5)
    assert isinstance(result.get("error"), Locked)


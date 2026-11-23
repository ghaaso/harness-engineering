from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_gateway_error_is_kept_for_the_retry(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)

    def gateway_down(channel, to, body):
        raise ConnectionError("SMS gateway can't be reached")

    counts = reminders.send_due(conn, gateway_down, now=SLOT - timedelta(hours=23))
    row = conn.execute("SELECT status, attempts, last_error FROM reminders").fetchone()
    assert counts["retry"] == 1
    assert (row["status"], row["attempts"], row["last_error"]) == ("pending", 1, "SMS gateway can't be reached")


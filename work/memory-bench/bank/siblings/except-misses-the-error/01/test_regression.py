from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, imports, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


class GatewayError(Exception):
    pass


def failing_gateway(channel, to, body):
    raise GatewayError("503 Service Unavailable")

def test_a_gateway_failure_is_put_back_for_a_retry(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    counts = reminders.send_due(conn, failing_gateway, now=NOW + timedelta(hours=2))
    row = conn.execute("SELECT status, attempts, last_error FROM reminders").fetchone()
    assert (counts["retry"], row["status"], row["attempts"], row["last_error"]) == (1, "pending", 1, "503 Service Unavailable")


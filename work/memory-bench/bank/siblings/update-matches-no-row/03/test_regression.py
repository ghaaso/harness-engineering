from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)


def count(conn, table):
    return conn.execute(f"SELECT count(*) AS n FROM {table}").fetchone()["n"]

def test_a_sent_reminder_is_not_sent_again(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    outbox = []
    for minutes in (120, 125):
        reminders.send_due(conn, lambda channel, to, body: outbox.append(to), now=NOW + timedelta(minutes=minutes))
    status = conn.execute("SELECT status FROM reminders").fetchone()["status"]
    assert (status, outbox) == ("sent", ["+923001234567"])


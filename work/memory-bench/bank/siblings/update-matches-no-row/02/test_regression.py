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

def test_a_refund_on_a_paid_bill_reopens_it(conn, patient):
    bill = issued(conn, patient, 300_000)
    paid = billing.record_payment(conn, bill["id"], 300_000, method="cash", now=NOW)
    billing.refund(conn, paid["id"], 100_000, reason="charged twice for the dressing", now=NOW)
    after = billing.get(conn, bill["id"])
    assert (after["status"], after["paid_paise"]) == ("issued", 200_000)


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

def test_paying_the_whole_bill_marks_it_paid(conn, patient):
    bill = issued(conn, patient, 150_000)
    billing.record_payment(conn, bill["id"], 150_000, method="cash", key="desk1-0001", now=NOW)
    assert (billing.get(conn, bill["id"])["status"], count(conn, "payments")) == ("paid", 1)


from datetime import datetime, timezone

from clinic_lite import appointments, billing, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_a_retried_card_payment_is_taken_once(conn, patient):
    bill = issued(conn, patient, 300_000)
    first = billing.record_payment(conn, bill["id"], 100_000, method="card", reference="4417", key="till2-0093", now=NOW)
    again = billing.record_payment(conn, bill["id"], 100_000, method="card", reference="4417", key="till2-0093", now=NOW)
    assert (again["id"], billing.get(conn, bill["id"])["paid_paise"]) == (first["id"], 100_000)


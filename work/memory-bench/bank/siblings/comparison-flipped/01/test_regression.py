from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, reminders, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_the_aged_balances_list_each_unpaid_bill(conn, patient):
    first = issued_invoice(conn, patient, NOW)
    second = issued_invoice(conn, patient, NOW + timedelta(days=1))
    report = reports.outstanding(conn, date(2026, 4, 1))
    assert [row["number"] for row in report["invoices"]] == [first["number"], second["number"]]

